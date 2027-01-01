//! AppKit owns windows. Rust retains the sources, temporary files and jobs.
//! Only preview pages cross this boundary, never the full tables.
use crate::{
    aggregate::{Metric, Op, parse},
    commands::{GROUPS, heads},
    i18n::Languages,
    patterns::{Pattern, Patterns},
    session::Tab,
    table::{Format, LIMIT, folder_candidate},
    tree::{Tree, check_path},
};
use anyhow::{Context, Result, bail, ensure};
use encoding_rs::{EUC_KR, GBK, SHIFT_JIS, UTF_8};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::{CStr, CString, c_char},
    path::PathBuf,
    sync::atomic::Ordering,
};

unsafe extern "C" {
    fn nanshe_run();
}

pub fn run() {
    let dir = crate::config_dir();
    #[cfg(debug_assertions)]
    let _profile = (std::env::args().skip(1).eq(["--nanshe-ui-test"]))
        .then(|| tempfile::tempdir().expect("temporary profile"));
    #[cfg(debug_assertions)]
    let dir = _profile.as_ref().map(|p| p.path().to_owned()).or(dir);
    STATE.with(|s| s.replace(Some(Workspace::new(dir))));
    // SAFETY: Rust main calls the linked Swift entry point once, on the main thread.
    unsafe { nanshe_run() }
    STATE.with(|s| s.take());
}

thread_local! {static STATE:RefCell<Option<Workspace>> = const { RefCell::new(None) };}

#[unsafe(no_mangle)]
extern "C" fn nanshe_art() -> *const u8 {
    include_bytes!(concat!(env!("OUT_DIR"), "/mascot.rgba")).as_ptr()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn nanshe_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: Core.swift releases each pointer returned by into_raw exactly once.
        drop(unsafe { CString::from_raw(ptr) });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn nanshe_call(ptr: *const c_char) -> *mut c_char {
    let reply = std::panic::catch_unwind(|| -> Result<Value> {
        ensure!(!ptr.is_null(), "Missing request");
        // SAFETY: withCString supplies a valid NUL-terminated buffer for this call.
        let req: Request = serde_json::from_slice(unsafe { CStr::from_ptr(ptr) }.to_bytes())?;
        if let Action::Scan { tree } = req.action {
            return Ok(serde_json::to_value(tree.scan())?);
        }
        STATE.with(|s| {
            s.borrow_mut()
                .as_mut()
                .context("Not on main thread")?
                .handle(req)
        })
    });
    let value = match reply {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => json!({"failure":format!("{e:#}")}),
        Err(_) => json!({"failure":"Internal error"}),
    };
    CString::new(value.to_string()).unwrap().into_raw()
}

#[derive(Deserialize)]
struct Request {
    #[serde(default)]
    id: u64,
    #[serde(flatten)]
    action: Action,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
enum Action {
    Catalog,
    Language {
        code: String,
    },
    Theme {
        dark: bool,
    },
    Width {
        width: f32,
    },
    Scan {
        tree: Tree,
    },
    Open {
        path: PathBuf,
        folder: bool,
    },
    Sample,
    Duplicate,
    Close,
    State,
    Preview {
        output: bool,
    },
    Numeric {
        col: usize,
    },
    Poll,
    Stop,
    Run,
    Save {
        path: PathBuf,
    },
    Reload {
        format: Format,
        header: bool,
        encoding: String,
    },
    Undo,
    Redo,
    Key {
        col: usize,
    },
    AllKeys,
    ClearKeys,
    Metrics {
        col: usize,
        metrics: Vec<Metric>,
    },
    Rows {
        alias: Option<String>,
    },
    Output {
        format: Format,
    },
    Register {
        name: String,
        auto: bool,
    },
    Apply {
        index: usize,
    },
    Remove {
        index: usize,
    },
}

struct Workspace {
    tabs: HashMap<u64, Tab>,
    next: u64,
    languages: Languages,
    patterns: Patterns,
    warning: String,
}
impl Workspace {
    fn new(dir: Option<PathBuf>) -> Self {
        let languages = Languages::load(dir);
        let mut warning = String::new();
        let patterns = Patterns::load(languages.config_dir()).unwrap_or_else(|e| {
            warning = format!("{e:#}");
            Patterns::default()
        });
        Self {
            tabs: HashMap::new(),
            next: 0,
            languages,
            patterns,
            warning,
        }
    }

    fn catalog(&self) -> Value {
        let (choice, language) = self.languages.codes();
        let groups = GROUPS
            .iter()
            .map(|group| {
                group
                    .iter()
                    .map(|c| {
                        json!({
                            "id":format!("{c:?}"),"title":c.title(),"labels":c.labels()
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let operations = Op::ALL
            .iter()
            .map(|op| {
                json!({
                    "id":op.id(),"title":op.label(),"numeric":op.requires_number()
                })
            })
            .collect::<Vec<_>>();
        let patterns = self
            .patterns
            .items
            .iter()
            .map(|p| json!({"name":p.name,"auto":p.auto}))
            .collect::<Vec<_>>();
        json!({"choice":choice,"language":language,"dark":self.languages.dark(),"width":self.languages.width(),
            "groups":groups,"heads":heads(),"operations":operations,"patterns":patterns,
            "version":env!("CARGO_PKG_VERSION"),"warning":self.warning,"limit":LIMIT})
    }

    fn add(&mut self, tab: Tab) -> u64 {
        self.next += 1;
        self.tabs.insert(self.next, tab);
        self.next
    }
    fn handle(&mut self, req: Request) -> Result<Value> {
        use Action::*;
        let mut id = req.id;
        let dir = self.languages.config_dir();
        match req.action {
            Catalog => return Ok(self.catalog()),
            Language { code } => {
                self.languages.select(&code)?;
                return Ok(self.catalog());
            }
            Theme { dark } => {
                self.languages.save_dark(dark);
                return Ok(self.catalog());
            }
            Width { width } => {
                ensure!((168.0..=416.0).contains(&width), "Invalid width");
                self.languages.save_width(width);
                return Ok(Value::Null);
            }
            Sample => id = self.add(Tab::sample(&self.patterns)?),
            Open { path, folder } => {
                if folder {
                    check_path(&path, false)?;
                    ensure!(
                        folder_candidate(&path),
                        tr!(
                            "「すべてのファイルから選択」を使ってください",
                            "Use Open from all files",
                            "请选择从所有文件中选择",
                            "모든 파일에서 선택하세요"
                        )
                    );
                }
                let path = path.canonicalize()?;
                let format = Format::detect(&path)?;
                id = self.add(Tab::new(path, format, None, &self.patterns));
            }
            Remove { index } => {
                ensure!(index < self.patterns.items.len(), "Unknown pattern");
                self.patterns.remove(dir, index)?;
                self.remap();
                return Ok(self.catalog());
            }
            action => {
                let t = self.tabs.get_mut(&id).context("Unknown tab")?;
                let cols = t.source.as_ref().map_or(0, |s| s.preview.headers.len());
                match action {
                    State => {}
                    Preview { output } => {
                        return if output {
                            Ok(serde_json::to_value(
                                &t.report.as_ref().context("No result")?.preview,
                            )?)
                        } else {
                            Ok(serde_json::to_value(
                                &t.source.as_ref().context("No source")?.preview,
                            )?)
                        };
                    }
                    Numeric { col } => {
                        ensure!(col < cols, "Invalid column");
                        return Ok(json!(
                            t.source
                                .as_ref()
                                .unwrap()
                                .preview
                                .rows
                                .iter()
                                .all(|r| r[col].is_empty() || parse(&r[col]).is_ok())
                        ));
                    }
                    Poll => {
                        t.poll();
                        return Ok(
                            json!({"rows":t.job.as_ref().map(|j|j.progress.rows.load(Ordering::Relaxed))}),
                        );
                    }
                    Stop => {
                        if let Some(j) = &t.job
                            && !j.saving
                        {
                            j.progress.cancel.store(true, Ordering::Relaxed)
                        }
                    }
                    _ if t.job.is_some() => bail!("Job in progress"),
                    Close => {
                        self.tabs.remove(&id);
                        return Ok(Value::Null);
                    }
                    Duplicate => {
                        let mut copy = t.duplicate();
                        copy.copy_number = self
                            .tabs
                            .values()
                            .filter(|v| v.path == copy.path)
                            .map(|v| v.copy_number)
                            .max()
                            .unwrap_or(1)
                            + 1;
                        id = self.add(copy);
                    }
                    Reload {
                        format,
                        header,
                        encoding,
                    } => {
                        let encoding = [UTF_8, SHIFT_JIS, EUC_KR, GBK]
                            .into_iter()
                            .find(|e| e.name() == encoding)
                            .context("Unknown encoding")?;
                        t.options = crate::table::Import {
                            format,
                            header,
                            encoding,
                        };
                        t.reload(&self.patterns)
                    }
                    _ if cols == 0 => bail!("No source"),
                    Run => t.launch(None),
                    Save { mut path } => {
                        ensure!(t.report.is_some(), "No summary");
                        if path.extension().is_none() {
                            path.set_extension(t.plan.output.ext());
                        }
                        t.launch(Some(path))
                    }
                    Undo | Redo => t.history(matches!(action, Redo)),
                    Register { name, auto } => {
                        self.patterns.register(
                            dir,
                            Pattern::new(&name, auto, t.source.as_ref().unwrap(), &t.plan),
                        )?;
                        t.pattern_name = Some(name.trim().to_owned());
                        self.remap();
                        return Ok(self.catalog());
                    }
                    Metrics { col, metrics } => {
                        ensure!(
                            col < cols
                                && metrics.iter().all(|m| m.col == col
                                    && m.op != Op::Rows
                                    && m.percentile <= 100),
                            "Invalid metric"
                        );
                        t.set_metrics(col, metrics)
                    }
                    change => {
                        let before = t.plan.clone();
                        match change {
                            Key { col } => {
                                ensure!(col < cols && !t.plan.has_metric(col), "Invalid key");
                                if t.plan.keys.contains(&col) {
                                    t.plan.keys.retain(|k| *k != col)
                                } else {
                                    t.plan.keys.push(col)
                                }
                            }
                            AllKeys => {
                                t.plan.keys = (0..cols).filter(|&i| !t.plan.has_metric(i)).collect()
                            }
                            ClearKeys => t.plan.keys.clear(),
                            Rows { alias } => {
                                if let Some(alias) = alias {
                                    if let Some(m) =
                                        t.plan.metrics.iter_mut().find(|m| m.op == Op::Rows)
                                    {
                                        m.alias = alias
                                    } else {
                                        let mut m = Metric::new(0, Op::Rows);
                                        m.alias = alias;
                                        t.plan.metrics.push(m)
                                    }
                                } else {
                                    t.plan.metrics.retain(|m| m.op != Op::Rows)
                                }
                            }
                            Output { format } => t.plan.output = format,
                            Apply { index } => {
                                t.plan = t
                                    .mapped
                                    .get(index)
                                    .and_then(Clone::clone)
                                    .context("Incompatible pattern")?;
                                t.pattern_name = Some(self.patterns.items[index].name.clone());
                            }
                            _ => bail!("Unknown change"),
                        }
                        t.changed(before);
                    }
                }
            }
        }
        let t = &self.tabs[&id];
        Ok(json!({
            "id":id,"name":t.name(),"path":t.sample.is_none().then_some(&t.path),
            "format":t.options.format,"header":t.options.header,"encoding":t.options.encoding.name(),
            "plan":t.plan,"sourceBytes":t.source.as_ref().map(|s|s.bytes),
            "normalized":t.source.as_ref().is_some_and(|s|s.original_headers.is_some()),
            "report":t.report.as_ref().map(|r|json!({"rows":r.count,"groups":r.groups,"bytes":r.bytes})),
            "undo":!t.undo.is_empty(),"redo":!t.redo.is_empty(),"error":t.error,"saved":t.saved,
            "busy":t.job.is_some(),"saving":t.job.as_ref().is_some_and(|j|j.saving),
            "pattern":t.current_pattern(&self.patterns),"compatible":t.mapped.iter().map(Option::is_some).collect::<Vec<_>>()
        }))
    }
    fn remap(&mut self) {
        for t in self.tabs.values_mut() {
            t.map_patterns(&self.patterns)
        }
    }
}
