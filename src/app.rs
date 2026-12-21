use crate::{
    aggregate::{Metric, Op},
    fonts::setup_fonts,
    i18n::{self, Languages},
    table::*,
};
use eframe::egui::{self, *};
use encoding_rs::{EUC_KR, GBK, SHIFT_JIS, UTF_8};
use std::{
    io::Write,
    path::PathBuf,
    sync::{Arc, atomic::Ordering, mpsc},
    time::Duration,
};
use tempfile::NamedTempFile;

#[path = "chrome.rs"]
mod chrome;
#[path = "folders.rs"]
mod folders;
#[path = "icons.rs"]
mod icons;
use chrome::{Chrome, Command};

const INK: Color32 = Color32::from_rgb(66, 42, 36);
const RUST: Color32 = Color32::from_rgb(165, 57, 28);
const PALE: Color32 = Color32::from_rgb(255, 245, 235);
const LINE: Color32 = Color32::from_rgb(232, 214, 203);
const MUTED: Color32 = Color32::from_rgb(130, 100, 86);
const GREEN: Color32 = Color32::from_rgb(24, 114, 83);
struct Colors {
    ink: Color32,
    accent: Color32,
    muted: Color32,
    surface: Color32,
    strip: Color32,
    paper: Color32,
    line: Color32,
    alt: Color32,
    selected: Color32,
    success: Color32,
    green: Color32,
}
fn colors(ui: &Ui) -> Colors {
    theme_colors(ui.visuals().dark_mode)
}
fn theme_colors(dark: bool) -> Colors {
    let rgb = Color32::from_rgb;
    if dark {
        Colors {
            ink: rgb(248, 232, 220),
            accent: rgb(255, 161, 118),
            muted: rgb(205, 180, 162),
            surface: rgb(49, 41, 39),
            strip: rgb(60, 48, 44),
            paper: rgb(34, 30, 29),
            line: rgb(84, 68, 62),
            alt: rgb(41, 36, 34),
            selected: rgb(102, 56, 36),
            success: rgb(29, 65, 54),
            green: rgb(114, 226, 181),
        }
    } else {
        Colors {
            ink: INK,
            accent: RUST,
            muted: MUTED,
            surface: PALE,
            strip: rgb(249, 236, 225),
            paper: Color32::WHITE,
            line: LINE,
            alt: rgb(255, 251, 247),
            selected: rgb(255, 222, 185),
            success: rgb(233, 247, 239),
            green: GREEN,
        }
    }
}

fn primary(text: &str) -> Button<'_> {
    Button::new(RichText::new(text).color(Color32::WHITE).strong())
        .fill(RUST)
        .min_size(vec2(112., 29.))
}
fn bar(fill: Color32) -> Frame {
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::symmetric(12, 6))
}
fn title(ui: &mut Ui, glyph: &str, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(16., 16.), Sense::hover());
    icons::paint(ui, rect, glyph, colors(ui).accent);
    ui.label(
        RichText::new(text)
            .size(15.)
            .strong()
            .color(colors(ui).accent),
    );
}

enum Done {
    Run(Report),
    Saved(PathBuf),
}
struct Job {
    progress: Arc<Progress>,
    saving: bool,
    rx: mpsc::Receiver<anyhow::Result<Done>>,
}
struct Tab {
    path: PathBuf,
    sample: Option<Arc<NamedTempFile>>,
    options: Import,
    source: Option<Arc<Source>>,
    plan: Plan,
    report: Option<Arc<Report>>,
    job: Option<Job>,
    error: String,
    saved: Option<PathBuf>,
    view: Command,
    undo: Vec<Plan>,
    redo: Vec<Plan>,
    search: Option<String>,
    focus_search: bool,
    scroll_add: bool,
    copy_number: usize,
}
impl Tab {
    fn new(path: PathBuf, sample: Option<NamedTempFile>) -> Self {
        let format = Format::for_path(&path);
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
            view: Command::Input,
            undo: vec![],
            redo: vec![],
            search: None,
            focus_search: false,
            scroll_add: false,
            copy_number: 1,
        };
        tab.reload();
        tab
    }
    fn name(&self) -> String {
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
    fn duplicate(&self) -> Self {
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
            view: self.view,
            undo: vec![],
            redo: vec![],
            search: None,
            focus_search: false,
            scroll_add: false,
            copy_number: 1,
        }
    }
    fn add_metric(&mut self) {
        let col = self.plan.metrics.last().map_or(0, |m| m.col);
        self.plan.metrics.push(Metric::new(col, Op::Sum));
        self.scroll_add = true;
    }
    fn changed(&mut self, before: Plan) {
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
    fn history(&mut self, redo: bool) {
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
        self.view = Command::Input;
        self.report = None;
        self.saved = None;
        self.error.clear()
    }
    fn reload(&mut self) {
        self.invalidate();
        self.undo.clear();
        self.redo.clear();
        self.search = None;
        let old = self.source.take();
        match Source::open(self.path.clone(), self.options) {
            Ok(src) => {
                if old.is_none_or(|s| s.preview.headers != src.preview.headers) {
                    self.plan = Plan {
                        keys: vec![],
                        metrics: vec![Metric::new(0, Op::Rows)],
                        output: self.options.format,
                    };
                }
                self.source = Some(Arc::new(src))
            }
            Err(e) => self.error = format!("{e:#}"),
        }
    }
    fn start(&mut self, save: bool) {
        if self.job.is_some() {
            return;
        }
        let Some(source) = self.source.clone() else {
            return;
        };
        let dest = if save {
            let Some(report) = self.report.clone() else {
                return;
            };
            let ext = self.plan.output.ext();
            let stem = if self.sample.is_some() {
                "orders".into()
            } else {
                self.path.file_stem().unwrap_or_default().to_string_lossy()
            };
            let mut dialog = rfd::FileDialog::new()
                .add_filter(ext, [ext].as_slice())
                .set_file_name(format!("{stem}_summary.{ext}"));
            if self.sample.is_none()
                && let Some(dir) = self.path.parent()
            {
                dialog = dialog.set_directory(dir)
            }
            let Some(mut path) = dialog.save_file() else {
                return;
            };
            if path.extension().is_none() {
                path.set_extension(ext);
            }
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
            saving: save,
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
    fn poll(&mut self, ctx: &Context) {
        if let Some(job) = &self.job {
            ctx.request_repaint_after(Duration::from_millis(75));
            match job.rx.try_recv() {
                Ok(Ok(Done::Run(r))) => {
                    self.view = Command::Split;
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
    fn sidebar(&mut self, ui: &mut Ui) {
        ui.spacing_mut().scroll = egui::style::ScrollStyle::thin();
        ui.set_width(ui.available_width());
        let previous = self.options;
        ui.horizontal(|ui| {
            title(
                ui,
                "file-text",
                tr!("読込設定", "Import", "导入设置", "가져오기"),
            )
        });
        ui.horizontal(|ui| {
            format_picker(ui, &mut self.options.format);
            ComboBox::from_id_salt("encoding")
                .selected_text(self.options.encoding.name())
                .show_ui(ui, |ui| {
                    for e in [UTF_8, SHIFT_JIS, GBK, EUC_KR] {
                        ui.selectable_value(&mut self.options.encoding, e, e.name());
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.options.header,
                tr!(
                    "先頭行を列名にする",
                    "First row as headers",
                    "首行为列名",
                    "첫 행을 열 이름으로"
                ),
            );
            if ui
                .button(tr!("再読込", "Reload", "重新加载", "다시 열기"))
                .clicked()
                || previous != self.options
            {
                self.reload()
            }
        });
        ui.separator();
        let Some(source) = &self.source else { return };
        let headers = &source.preview.headers;
        let before = self.plan.clone();
        let plan = &mut self.plan;
        ui.horizontal(|ui| {
            title(
                ui,
                "key",
                tr!("グループキー", "Group by", "分组列", "그룹 키"),
            );
            ui.weak(plan.keys.len().to_string());
            if !plan.keys.is_empty()
                && ui
                    .small_button(tr!("解除", "Clear", "清除", "지우기"))
                    .clicked()
            {
                plan.keys.clear()
            }
        });
        if let Some(query) = &mut self.search {
            let close = ui
                .horizontal(|ui| {
                    let r = ui.add(
                        TextEdit::singleline(query)
                            .desired_width(ui.available_width() - 50.)
                            .hint_text(Command::Find.title()),
                    );
                    if self.focus_search {
                        r.request_focus();
                        r.scroll_to_me(Some(Align::Center));
                        self.focus_search = false;
                    }
                    ui.button("×")
                        .on_hover_text(Command::ClearFind.title())
                        .clicked()
                        || (r.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)))
                })
                .inner;
            if close {
                self.search = None
            }
        }
        let filter = self.search.as_deref().unwrap_or("").to_lowercase();
        ScrollArea::vertical()
            .id_salt(("keys", &filter))
            .max_height(166.)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (i, col) in headers.iter().enumerate() {
                    if !filter.is_empty() && !col.to_lowercase().contains(&filter) {
                        continue;
                    }
                    let order = plan.keys.iter().position(|k| *k == i);
                    let mut selected = order.is_some();
                    let prefix = order.map_or("   ".into(), |x| format!("{}.", x + 1));
                    if ui
                        .add(Checkbox::new(&mut selected, format!("{prefix}  {col}")))
                        .changed()
                    {
                        if selected {
                            plan.keys.push(i)
                        } else {
                            plan.keys.retain(|k| *k != i)
                        }
                    }
                }
            });
        if plan.keys.is_empty() {
            ui.weak(tr!(
                "未選択なら表全体を集計",
                "Leave empty for a grand total",
                "不选择则汇总全表",
                "선택하지 않으면 전체 표 집계"
            ));
        }
        ui.separator();
        ui.horizontal(|ui| {
            title(
                ui,
                "sigma",
                tr!("集計方法", "Metrics", "统计方式", "집계 방식"),
            );
            if ui
                .button(tr!("+ 追加", "+ Add", "+ 添加", "+ 추가"))
                .clicked()
            {
                let col = plan.metrics.last().map_or(0, |m| m.col);
                plan.metrics.push(Metric::new(col, Op::Sum));
                self.scroll_add = true;
            }
        });
        let mut remove = None;
        for (i, m) in plan.metrics.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("op")
                        .width(140.)
                        .truncate()
                        .selected_text(m.op.label())
                        .show_ui(ui, |ui| {
                            for &op in Op::ALL {
                                ui.selectable_value(&mut m.op, op, op.label());
                            }
                        });
                    if m.op != Op::Rows {
                        ComboBox::from_id_salt("col")
                            .width((ui.available_width() - 36.).max(72.))
                            .truncate()
                            .selected_text(&headers[m.col])
                            .show_ui(ui, |ui| {
                                for (j, name) in headers.iter().enumerate() {
                                    ui.selectable_value(&mut m.col, j, name);
                                }
                            });
                    }
                    if ui.button("×").clicked() {
                        remove = Some(i)
                    }
                });
                if m.op == Op::Percentile {
                    ui.add(Slider::new(&mut m.percentile, 0..=100).suffix("%"));
                }
                if matches!(m.op, Op::Join | Op::Unique) {
                    ui.horizontal(|ui| {
                        ui.label(tr!("区切り", "Separator", "分隔符", "구분자"));
                        ui.text_edit_singleline(&mut m.separator);
                    });
                }
                ui.horizontal(|ui| {
                    ui.weak(tr!("出力名", "Name", "列名", "이름"));
                    let hint = m.name(headers);
                    ui.add(
                        TextEdit::singleline(&mut m.alias)
                            .hint_text(hint)
                            .desired_width(f32::INFINITY),
                    );
                });
                ui.add_space(5.);
            });
        }
        if let Some(i) = remove {
            plan.metrics.remove(i);
        }
        ui.separator();
        ui.horizontal(|ui| {
            title(ui, "save", tr!("出力", "Output", "输出", "출력"));
            format_picker(ui, &mut plan.output);
            ui.weak("UTF-8");
        });
        if self.scroll_add {
            ui.scroll_to_cursor(Some(Align::BOTTOM));
            self.scroll_add = false;
        }
        self.changed(before);
    }
}

fn format_picker(ui: &mut Ui, f: &mut Format) {
    ui.selectable_value(f, Format::Csv, "CSV");
    ui.selectable_value(f, Format::Tsv, "TSV");
}

pub struct Desktop {
    chrome: Chrome,
    languages: Languages,
    tabs: Vec<Tab>,
    active: usize,
    icon: TextureHandle,
    mascot: TextureHandle,
    error: String,
}
impl Desktop {
    pub fn new(ctx: &Context, languages: Languages) -> Self {
        setup_fonts(ctx);
        ctx.set_theme(if languages.dark() {
            Theme::Dark
        } else {
            Theme::Light
        });
        for theme in [Theme::Light, Theme::Dark] {
            ctx.style_mut_of(theme, |s| {
                let c = theme_colors(theme == Theme::Dark);
                s.visuals.override_text_color = Some(c.ink);
                s.visuals.panel_fill = c.paper;
                s.visuals.window_fill = c.paper;
                s.visuals.window_stroke = Stroke::new(1_f32, c.line);
                s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, c.line);
                s.visuals.widgets.inactive.bg_stroke = Stroke::new(1_f32, c.line);
                s.visuals.widgets.inactive.weak_bg_fill = c.alt;
                s.visuals.widgets.hovered.weak_bg_fill = c.strip;
                s.visuals.widgets.hovered.bg_stroke = Stroke::new(1_f32, c.accent);
                s.visuals.selection.bg_fill = c.selected;
                s.visuals.selection.stroke = Stroke::new(1.5_f32, c.accent);
                s.spacing.interact_size.y = 24.;
                s.spacing.item_spacing = vec2(7., 5.);
                s.spacing.button_padding = vec2(8., 4.);
                s.text_styles
                    .insert(TextStyle::Button, FontId::proportional(14.));
                s.text_styles
                    .insert(TextStyle::Body, FontId::proportional(14.));
            });
        }
        let texture = |name, size, data: &[u8]| {
            ctx.load_texture(
                name,
                ColorImage::from_rgba_unmultiplied(size, data),
                TextureOptions::LINEAR,
            )
        };
        let mut app = Self {
            chrome: Chrome::new(languages.width()),
            languages,
            tabs: vec![],
            active: 0,
            error: String::new(),
            icon: texture(
                "icon",
                [256, 256],
                include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")),
            ),
            mascot: texture(
                "mascot",
                [396, 600],
                include_bytes!(concat!(env!("OUT_DIR"), "/mascot.rgba")),
            ),
        };
        for path in std::env::args_os().skip(1) {
            app.open(path.into())
        }
        app
    }
    fn open(&mut self, path: PathBuf) {
        let path = path.canonicalize().unwrap_or(path);
        if path.is_dir() {
            self.chrome.tree.add(path);
            self.chrome.folders_hidden = false;
            return;
        }
        self.chrome.reveal_tab = true;
        if let Some(i) = self.tabs.iter().position(|t| t.path == path) {
            if self.tabs.get(self.active).is_none_or(|t| t.path != path) {
                self.active = i
            }
            return;
        }
        self.active = self.tabs.len();
        self.tabs.push(Tab::new(path, None))
    }
    fn browse(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("CSV / TSV", &["csv", "tsv"])
            .pick_files()
        {
            for path in paths {
                self.open(path)
            }
        }
    }
    fn sample(&mut self) {
        let create = || -> std::io::Result<NamedTempFile> {
            let mut f = NamedTempFile::new()?;
            f.write_all(include_bytes!("../examples/orders.csv"))?;
            Ok(f)
        };
        match create() {
            Ok(f) => {
                let mut tab = Tab::new(f.path().into(), Some(f));
                tab.plan.keys = vec![0, 1];
                tab.plan.metrics = vec![
                    Metric::new(2, Op::Sum),
                    Metric::new(3, Op::Sum),
                    Metric::new(0, Op::Rows),
                ];
                tab.start(false);
                self.active = self.tabs.len();
                self.chrome.reveal_tab = true;
                self.tabs.push(tab)
            }
            Err(e) => self.error = e.to_string(),
        }
    }
    fn close(&mut self, i: usize) {
        if self.tabs.get(i).is_some_and(|t| t.job.is_none()) {
            self.tabs.remove(i);
            if i < self.active || self.active == self.tabs.len() {
                self.active = self.active.saturating_sub(1)
            }
        }
    }
    fn welcome(&mut self, ui: &mut Ui) {
        let h = (ui.available_height() - 54.)
            .min(490.)
            .min(ui.available_width() * 0.6);
        ui.add_space((ui.available_height() - h) * 0.45);
        ui.horizontal(|ui|{
     ui.add_space(((ui.available_width()-h*0.66-435.)/2.).max(0.));
     ui.image((self.mascot.id(),vec2(h*0.66,h)));
     ui.add_space(22.);
     ui.allocate_ui_with_layout(vec2(ui.available_width().min(390.),h),Layout::top_down(Align::Min),|ui|{
       ui.add_space(h*0.15);
       ui.label(RichText::new(tr!("集計して、ファイルを軽く。","Smaller files, row by row.","汇总数据，精简文件。","집계로 파일을 가볍게.")).size((ui.available_width()/14.).clamp(16.,26.)).strong().color(colors(ui).accent));
       ui.add_space(10.);
       ui.label(tr!("CSV・TSV をここにドロップ。複数の列でまとめて、必要な集計だけを新しいファイルに保存できます。","Drop CSV or TSV files here. Group rows by one or more columns and save the totals in a new file.","将 CSV 或 TSV 拖到此处。按多列分组，将需要的汇总数据另存为新文件。","CSV 또는 TSV 파일을 여기에 놓으세요. 여러 열로 그룹화하고 필요한 집계만 새 파일에 저장합니다."));
       ui.add_space(18.);
       if ui.add(primary(tr!("ファイルを開く","Open files","打开文件","파일 열기"))).clicked(){self.browse()}
       if ui.button(Command::Folder.title()).clicked(){self.dispatch(Command::Folder)}
       if ui.button(Command::Sample.title()).clicked(){self.sample()}
       ui.colored_label(RUST,&self.error);
     });
   });
    }
}

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        for tab in &mut self.tabs {
            tab.poll(ctx)
        }
        for file in ctx.input(|i| i.raw.dropped_files.clone()) {
            if let Some(path) = file.path {
                self.open(path)
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self
                .tabs
                .iter()
                .any(|t| t.job.as_ref().is_some_and(|j| j.saving))
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose)
        }
        self.header(ctx);
        let c = theme_colors(ctx.style().visuals.dark_mode);
        if let Some(tab) = self.tabs.get_mut(self.active) {
            TopBottomPanel::bottom("status")
                .frame(bar(c.surface))
                .show(ctx, |ui| {
                    if let Some(job) = &tab.job {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            if job.saving {
                                ui.label(tr!("保存中", "Saving", "正在保存", "저장 중"));
                            } else {
                                ui.label(format!(
                                    "{}  {}",
                                    tr!("集計中", "Processing", "处理中", "집계 중"),
                                    job.progress.rows.load(Ordering::Relaxed)
                                ));
                                if ui.button(Command::Stop.title()).clicked() {
                                    job.progress.cancel.store(true, Ordering::Relaxed)
                                }
                            }
                        });
                    } else if !tab.error.is_empty() {
                        ui.colored_label(c.accent, &tab.error);
                    } else if let Some(path) = &tab.saved {
                        ui.colored_label(
                            c.green,
                            format!(
                                "{}  {}",
                                tr!("保存しました", "Saved", "已保存", "저장됨"),
                                path.display()
                            ),
                        );
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "{}  {}  ·  {}  ·  {} B",
                                tr!(
                                    "プレビュー上限",
                                    "Preview limit",
                                    "预览上限",
                                    "미리보기 한도"
                                ),
                                LIMIT,
                                tab.options.encoding.name(),
                                tab.source.as_ref().map_or(0, |s| s.bytes)
                            ));
                            ui.separator();
                            ui.weak(tr!(
                                "集計・保存は全行が対象です",
                                "Aggregation and export include all rows",
                                "汇总和保存包含所有行",
                                "집계 및 저장은 모든 행을 포함합니다"
                            ));
                        });
                    }
                });
            if !self.chrome.hidden {
                SidePanel::left("config")
                    .default_width(325.)
                    .width_range(300.0..=(ctx.available_rect().width() - 320.).clamp(300., 480.))
                    .frame(bar(c.alt))
                    .show(ctx, |ui| {
                        ui.add_enabled_ui(tab.job.is_none(), |ui| {
                            ScrollArea::vertical()
                                .id_salt(("settings", self.active))
                                .show(ui, |ui| tab.sidebar(ui));
                        });
                    });
            }
            CentralPanel::default().frame(bar(c.paper)).show(ctx, |ui| {
                let Some(src) = &tab.source else {
                    ui.colored_label(c.accent, &tab.error);
                    return;
                };
                let keys = &tab.plan.keys;
                let h = ui.available_height();
                if tab.view != Command::Output {
                    ui.horizontal(|ui| {
                        title(
                            ui,
                            "table-2",
                            tr!("元データ", "Source", "源数据", "원본 데이터"),
                        );
                        ui.add(
                            Label::new(
                                RichText::new(format!(
                                    "{}   /   {}",
                                    tab.name(),
                                    src.options.format.ext().to_uppercase()
                                ))
                                .color(c.muted),
                            )
                            .truncate(),
                        )
                        .on_hover_text(tab.name());
                    });
                    grid(
                        ui,
                        &src.preview,
                        keys,
                        if tab.view == Command::Split {
                            h * 0.36
                        } else {
                            if tab.report.is_some() {
                                h - 36.
                            } else {
                                h - 75.
                            }
                        },
                        "input",
                    );
                    ui.add_space(5.);
                }
                if let Some(r) = &tab.report
                    && tab.view != Command::Input
                {
                    let delta = 100. * (r.bytes as f64 / src.bytes as f64 - 1.);
                    Frame::new()
                        .fill(if delta < 0. { c.success } else { c.surface })
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.strong(format!(
                                    "{}   {} → {}",
                                    tr!("行数", "Rows", "行数", "행 수"),
                                    r.count,
                                    r.groups
                                ));
                                ui.separator();
                                ui.label(format!("{} B  →  {} B", src.bytes, r.bytes));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{delta:+.1}%"))
                                            .size(20.)
                                            .strong()
                                            .color(if delta < 0. { c.green } else { c.accent }),
                                    );
                                });
                            });
                        });
                    ui.horizontal(|ui| {
                        title(
                            ui,
                            "summary",
                            tr!("集計結果", "Summary", "汇总结果", "집계 결과"),
                        );
                        ui.weak(format!(
                            "UTF-8   /   {}",
                            tab.plan.output.ext().to_uppercase()
                        ));
                    });
                    grid(
                        ui,
                        &r.preview,
                        &(0..keys.len()).collect::<Vec<_>>(),
                        ui.available_height() - 2.,
                        "result",
                    );
                } else if tab.job.is_none() && tab.report.is_none() {
                    ui.colored_label(
                        c.muted,
                        tr!(
                            "キーと集計方法を選んで「集計する」を押してください。",
                            "Choose keys and metrics, then select Aggregate.",
                            "选择分组列和统计方式后点击开始汇总。",
                            "키와 집계 방식을 선택한 후 집계 실행을 누르세요."
                        ),
                    );
                }
            });
        } else {
            CentralPanel::default()
                .frame(bar(c.surface))
                .show(ctx, |ui| self.welcome(ui));
        }
    }
}

fn grid(ui: &mut Ui, preview: &Preview, keys: &[usize], height: f32, id: &str) {
    let c = colors(ui);
    let width = ui.available_width();
    let col = ((width - 62.) / preview.headers.len() as f32).clamp(106., 215.);
    let height = height.max(60.);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter()
        .rect_stroke(rect, 0., Stroke::new(1_f32, c.line), StrokeKind::Inside);
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect.shrink(1.)));
    child.spacing_mut().scroll = egui::style::ScrollStyle::thin();
    ScrollArea::both()
        .id_salt(id)
        .auto_shrink([false, false])
        .show_viewport(&mut child, |ui, view| {
            let origin = ui.min_rect().min;
            let full = 52. + col * preview.headers.len() as f32;
            let row_h = 27.;
            ui.set_min_size(vec2(full, (preview.rows.len() + 1) as f32 * row_h));
            let first = ((view.left() - 52.) / col).floor() as usize;
            let end = ((view.right() / col).ceil() as usize).min(preview.headers.len());
            let draw = |row: usize, y: f32, data: &[String]| {
                let bg = if row == 0 {
                    c.strip
                } else if row.is_multiple_of(2) {
                    c.alt
                } else {
                    c.paper
                };
                let p = ui.painter();
                p.rect_filled(
                    Rect::from_min_size(origin + vec2(0., y), vec2(full, row_h)),
                    0.,
                    bg,
                );
                p.text(
                    origin + vec2(24., y + row_h / 2.),
                    Align2::CENTER_CENTER,
                    if row == 0 {
                        "#".into()
                    } else {
                        row.to_string()
                    },
                    FontId::proportional(13.),
                    c.muted,
                );
                for (i, value) in data.iter().enumerate().take(end).skip(first) {
                    let cell = Rect::from_min_size(
                        origin + vec2(52. + i as f32 * col, y),
                        vec2(col, row_h),
                    );
                    let key = row == 0 && keys.contains(&i);
                    if key {
                        p.rect_filled(cell, 0., c.selected);
                    }
                    p.line_segment(
                        [cell.left_top(), cell.left_bottom()],
                        Stroke::new(1_f32, c.line),
                    );
                    let text: String = value.chars().take(120).collect();
                    p.with_clip_rect(cell.shrink(4.)).text(
                        cell.left_center() + vec2(9., 0.),
                        Align2::LEFT_CENTER,
                        text.replace(['\n', '\r'], " "),
                        FontId::proportional(14.),
                        if key { c.accent } else { c.ink },
                    );
                    if cell.contains(ui.ctx().pointer_hover_pos().unwrap_or_default())
                        && ui
                            .clip_rect()
                            .contains(ui.ctx().pointer_hover_pos().unwrap_or_default())
                    {
                        egui::show_tooltip_at_pointer(
                            ui.ctx(),
                            ui.layer_id(),
                            ui.id().with((row, i)),
                            |ui| {
                                ui.label(value.chars().take(2048).collect::<String>());
                            },
                        );
                    }
                }
            };
            for (i, row) in preview
                .rows
                .iter()
                .enumerate()
                .skip((view.top() / row_h) as usize)
            {
                let y = (i + 1) as f32 * row_h;
                if y > view.bottom() {
                    break;
                }
                draw(i + 1, y, row);
            }
            draw(0, view.top(), &preview.headers);
        });
}
