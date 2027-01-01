//! Per-document state and background work shared by the Rust and Swift frontends.
#[cfg(not(target_os = "macos"))]
use crate::commands::Command;
use crate::{
    aggregate::{Metric, Op},
    i18n,
    patterns::Patterns,
    table::*,
};
use encoding_rs::UTF_8;
use std::{
    io::Write,
    path::PathBuf,
    sync::{Arc, mpsc},
};
use tempfile::NamedTempFile;

enum Done {
    Run(Report),
    Saved(PathBuf),
}
pub(crate) struct Job {
    pub(crate) progress: Arc<Progress>,
    pub(crate) saving: bool,
    rx: mpsc::Receiver<anyhow::Result<Done>>,
}
pub(crate) struct Tab {
    pub(crate) path: PathBuf,
    pub(crate) sample: Option<Arc<NamedTempFile>>,
    pub(crate) options: Import,
    pub(crate) source: Option<Arc<Source>>,
    pub(crate) plan: Plan,
    pub(crate) report: Option<Arc<Report>>,
    pub(crate) job: Option<Job>,
    pub(crate) error: String,
    pub(crate) saved: Option<PathBuf>,
    #[cfg(not(target_os = "macos"))]
    pub(crate) view: Command,
    pub(crate) undo: Vec<Plan>,
    pub(crate) redo: Vec<Plan>,
    #[cfg(not(target_os = "macos"))]
    pub(crate) search: Option<String>,
    #[cfg(not(target_os = "macos"))]
    pub(crate) focus_search: bool,
    pub(crate) mapped: Vec<Option<Plan>>,
    pub(crate) pattern_name: Option<String>,
    #[cfg(not(target_os = "macos"))]
    pub(crate) split: f32,
    pub(crate) copy_number: usize,
}
impl Tab {
    pub(crate) fn sample(patterns: &Patterns) -> std::io::Result<Self> {
        let mut f = NamedTempFile::new()?;
        f.write_all(include_bytes!("../examples/orders.csv"))?;
        let mut tab = Tab::new(f.path().into(), Format::Csv, Some(f), patterns);
        tab.plan = Plan {
            keys: vec![0, 1],
            metrics: vec![
                Metric::new(2, Op::Sum),
                Metric::new(3, Op::Sum),
                Metric::new(0, Op::Rows),
            ],
            output: Format::Csv,
        };
        tab.pattern_name = None;
        tab.launch(None);
        Ok(tab)
    }
    pub(crate) fn map_patterns(&mut self, patterns: &Patterns) {
        self.mapped = patterns
            .items
            .iter()
            .map(|p| self.source.as_ref().and_then(|s| p.apply(s)))
            .collect();
    }

    pub(crate) fn current_pattern(&self, patterns: &Patterns) -> Option<usize> {
        let name = self.pattern_name.as_deref()?;
        patterns
            .items
            .iter()
            .zip(&self.mapped)
            .position(|(p, plan)| p.name == name && plan.as_ref() == Some(&self.plan))
    }

    pub(crate) fn new(
        path: PathBuf,
        format: Format,
        sample: Option<NamedTempFile>,
        patterns: &Patterns,
    ) -> Self {
        let mut tab = Self {
            path,
            sample: sample.map(Arc::new),
            options: Import {
                format,
                header: true,
                encoding: UTF_8,
            },
            source: None,
            plan: Plan {
                keys: vec![],
                metrics: vec![],
                output: format,
            },
            report: None,
            job: None,
            error: String::new(),
            saved: None,
            #[cfg(not(target_os = "macos"))]
            view: Command::Columns,
            undo: vec![],
            redo: vec![],
            #[cfg(not(target_os = "macos"))]
            search: None,
            #[cfg(not(target_os = "macos"))]
            focus_search: false,
            mapped: vec![],
            pattern_name: None,
            #[cfg(not(target_os = "macos"))]
            split: 0.48,
            copy_number: 1,
        };
        tab.reload(patterns);
        tab
    }
    pub(crate) fn name(&self) -> String {
        let name = self.filename();
        if self.copy_number == 1 {
            name
        } else {
            format!("{name} ({})", self.copy_number)
        }
    }
    fn filename(&self) -> String {
        if self.sample.is_some() {
            "orders.csv".into()
        } else {
            self.path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        }
    }
    pub(crate) fn duplicate(&self) -> Self {
        Self {
            path: self.path.clone(),
            sample: self.sample.clone(),
            options: self.options,
            source: self.source.clone(),
            plan: self.plan.clone(),
            report: self.report.clone(),
            job: None,
            error: String::new(),
            saved: None,
            #[cfg(not(target_os = "macos"))]
            view: self.view,
            undo: vec![],
            redo: vec![],
            #[cfg(not(target_os = "macos"))]
            search: None,
            #[cfg(not(target_os = "macos"))]
            focus_search: false,
            mapped: self.mapped.clone(),
            pattern_name: self.pattern_name.clone(),
            #[cfg(not(target_os = "macos"))]
            split: self.split,
            copy_number: 1,
        }
    }
    pub(crate) fn changed(&mut self, before: Plan) {
        if self.plan == before {
            return;
        }
        if self.undo.len() == 100 {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear();
        self.invalidate();
    }
    pub(crate) fn history(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(plan) = from.pop() {
            to.push(std::mem::replace(&mut self.plan, plan));
            self.invalidate()
        }
    }
    fn invalidate(&mut self) {
        #[cfg(not(target_os = "macos"))]
        {
            self.view = Command::Columns;
        }
        self.report = None;
        self.saved = None;
        self.error.clear()
    }
    pub(crate) fn reload(&mut self, patterns: &Patterns) {
        self.invalidate();
        self.undo.clear();
        self.redo.clear();
        #[cfg(not(target_os = "macos"))]
        {
            self.search = None;
        }
        self.mapped.clear();
        let old = self.source.take();
        match Source::open(self.path.clone(), self.options) {
            Ok(src) => {
                let changed = old.is_none_or(|s| {
                    s.options.header != src.options.header
                        || s.preview.headers != src.preview.headers
                        || s.original_headers != src.original_headers
                });
                self.source = Some(Arc::new(src));
                self.map_patterns(patterns);
                if changed {
                    let auto = patterns
                        .items
                        .iter()
                        .zip(&self.mapped)
                        .find_map(|(p, plan)| {
                            plan.as_ref().filter(|_| p.auto).map(|plan| (p, plan))
                        });
                    self.pattern_name = auto.map(|(p, _)| p.name.clone());
                    self.plan = auto.map(|(_, plan)| plan.clone()).unwrap_or(Plan {
                        keys: vec![],
                        metrics: vec![],
                        output: self.options.format,
                    });
                }
            }
            Err(e) => self.error = format!("{e:#}"),
        }
    }
    pub(crate) fn launch(&mut self, destination: Option<PathBuf>) {
        if self.job.is_some() {
            return;
        }
        let Some(source) = self.source.clone() else {
            return;
        };
        let dest = if let Some(path) = destination {
            let Some(report) = self.report.clone() else {
                return;
            };
            Some((report, path))
        } else {
            self.invalidate();
            None
        };
        self.error.clear();
        self.saved = None;
        let plan = self.plan.clone();
        let (tx, rx) = mpsc::channel();
        let progress = Arc::<Progress>::default();
        self.job = Some(Job {
            progress: progress.clone(),
            rx,
            saving: dest.is_some(),
        });
        let lang = i18n::language();
        std::thread::spawn(move || {
            i18n::set_language(lang);
            let result = match dest {
                Some((r, path)) => r.save(&path).map(|()| Done::Saved(path)),
                None => source.run(&plan, &progress).map(Done::Run),
            };
            let _ = tx.send(result);
        });
    }
    pub(crate) fn poll(&mut self) {
        if let Some(job) = &self.job {
            match job.rx.try_recv() {
                Ok(Ok(Done::Run(r))) => {
                    #[cfg(not(target_os = "macos"))]
                    {
                        self.view = Command::Split;
                    }
                    self.report = Some(Arc::new(r))
                }
                Ok(Ok(Done::Saved(path))) => self.saved = Some(path),
                Ok(Err(e)) => self.error = format!("{e:#}"),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => {
                    self.error = tr!(
                        "処理が中断されました",
                        "Job interrupted",
                        "任务中断",
                        "작업 중단"
                    )
                    .into()
                }
            }
            self.job = None;
        }
    }
}

impl Tab {
    // Keep the relative order of existing output fields, even if the columns
    // in a newly opened source file are in a different order.
    pub(crate) fn set_metrics(&mut self, col: usize, metrics: Vec<Metric>) {
        if self.plan.keys.contains(&col) {
            return;
        }
        let before = self.plan.clone();
        let mut edited = metrics.into_iter();
        self.plan.metrics.retain_mut(|m| {
            if m.op == Op::Rows || m.col != col {
                return true;
            }
            if let Some(next) = edited.next() {
                *m = next;
                true
            } else {
                false
            }
        });
        self.plan.metrics.extend(edited);
        self.changed(before);
    }
}
