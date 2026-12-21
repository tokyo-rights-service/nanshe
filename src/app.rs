use crate::{
    aggregate::{Metric, Op},
    fonts::setup_fonts,
    i18n::{self, Languages},
    patterns::Patterns,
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
#[path = "columns.rs"]
mod columns;
use columns::Editor;
#[path = "folders.rs"]
mod folders;
#[path = "icons.rs"]
mod icons;
use chrome::{Chrome, Command};

fn format_count(value: u64) -> String {
    let mut digits = value.to_string();
    let len = digits.len();
    for offset in (3..len).step_by(3) {
        digits.insert(len - offset, ',');
    }
    digits
}

#[test]
fn row_counts_group_digits_without_units() {
    assert_eq!(format_count(0), "0");
    assert_eq!(format_count(999), "999");
    assert_eq!(format_count(1_000), "1,000");
    assert_eq!(format_count(1_000_012), "1,000,012");
}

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
    mapped: Vec<Option<Plan>>,
    pattern_name: Option<String>,
    split: f32,
    copy_number: usize,
}
impl Tab {
    fn new(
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
            view: Command::Columns,
            undo: vec![],
            redo: vec![],
            search: None,
            focus_search: false,
            mapped: vec![],
            pattern_name: None,
            split: 0.48,
            copy_number: 1,
        };
        tab.reload(patterns);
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
            mapped: self.mapped.clone(),
            pattern_name: self.pattern_name.clone(),
            split: self.split,
            copy_number: 1,
        }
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
        self.view = Command::Columns;
        self.report = None;
        self.saved = None;
        self.error.clear()
    }
    fn reload(&mut self, patterns: &Patterns) {
        self.invalidate();
        self.undo.clear();
        self.redo.clear();
        self.search = None;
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
}

fn format_picker(ui: &mut Ui, f: &mut Format) {
    ui.selectable_value(f, Format::Csv, "CSV");
    ui.selectable_value(f, Format::Tsv, "TSV");
}

pub struct Desktop {
    chrome: Chrome,
    patterns: Patterns,
    editor: Option<Editor>,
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
        let (patterns, error) = match Patterns::load(languages.config_dir()) {
            Ok(patterns) => (patterns, String::new()),
            Err(e) => (
                Patterns::default(),
                format!(
                    "{} · {e:#}",
                    tr!(
                        "パターンを読み込めません",
                        "Could not load patterns",
                        "无法加载模式",
                        "패턴을 불러올 수 없습니다"
                    )
                ),
            ),
        };
        let mut app = Self {
            patterns,
            editor: None,
            chrome: Chrome::new(languages.width()),
            languages,
            tabs: vec![],
            active: 0,
            error,
            icon: ctx.load_texture(
                "icon",
                ColorImage::from_rgba_unmultiplied(
                    [256, 256],
                    include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")),
                ),
                TextureOptions::LINEAR,
            ),
            mascot: ctx.load_texture(
                "mascot",
                ColorImage::from_rgba_premultiplied(
                    [396, 600],
                    include_bytes!(concat!(env!("OUT_DIR"), "/mascot.rgba")),
                ),
                TextureOptions::LINEAR,
            ),
        };
        for path in std::env::args_os().skip(1) {
            app.open(path.into())
        }
        app
    }
    fn open_from_folder(&mut self, path: PathBuf) {
        self.error.clear();
        if !folder_candidate(&path) && !self.tabs.iter().any(|t| t.path == path) {
            self.error = format!(
                "{} · {}",
                path.file_name().unwrap_or_default().to_string_lossy(),
                tr!(
                    "この拡張子はフォルダから開けません。区切りテキストの場合は「ファイル」→「すべてのファイルから選択」を使ってください。",
                    "This extension cannot be opened from Folders. For delimited text, use File → Open from all files.",
                    "无法从文件夹打开此扩展名。对于分隔文本，请选择“文件”→“从所有文件中选择”。",
                    "폴더에서 이 확장자를 열 수 없습니다. 구분된 텍스트라면 파일 → 모든 파일에서 선택을 사용하세요."
                )
            );
            return;
        }
        self.open(path)
    }
    fn open(&mut self, path: PathBuf) {
        let path = path.canonicalize().unwrap_or(path);
        if path.is_dir() {
            self.chrome.tree.add(path);
            self.chrome.folders_hidden = false;
            return;
        }
        if let Some(i) = self.tabs.iter().position(|t| t.path == path) {
            self.chrome.reveal_tab = true;
            if self.tabs.get(self.active).is_none_or(|t| t.path != path) {
                self.active = i
            }
            return;
        }
        let format = match Format::detect(&path) {
            Ok(format) => format,
            Err(e) => {
                self.error = format!(
                    "{} · {e:#}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                );
                return;
            }
        };
        self.chrome.reveal_tab = true;
        self.active = self.tabs.len();
        self.tabs.push(Tab::new(path, format, None, &self.patterns))
    }
    fn browse(&mut self, all_files: bool) {
        let mut dialog = rfd::FileDialog::new();
        if !all_files {
            dialog = dialog.add_filter("CSV / TSV / TXT", &INPUT_EXTENSIONS);
            // AppKit merges filters. The unfiltered menu command works there too.
            #[cfg(not(target_os = "macos"))]
            {
                dialog = dialog.add_filter(
                    tr!("すべてのファイル", "All files", "所有文件", "모든 파일"),
                    &["*"],
                );
            }
        }
        if let Some(paths) = dialog.pick_files() {
            self.error.clear();
            for path in paths {
                self.open(path)
            }
        }
    }
    fn sample(&mut self) {
        self.error.clear();
        let create = || -> std::io::Result<NamedTempFile> {
            let mut f = NamedTempFile::new()?;
            f.write_all(include_bytes!("../examples/orders.csv"))?;
            Ok(f)
        };
        match create() {
            Ok(f) => {
                let mut tab = Tab::new(f.path().into(), Format::Csv, Some(f), &self.patterns);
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
    fn welcome_art(&self, ui: &mut Ui, height: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(height * 0.66, height), Sense::hover());
        let wordmark = if ui.visuals().dark_mode {
            colors(ui).ink
        } else {
            Color32::from_rgb(98, 29, 10)
        };
        // The wordmark begins at row 1006 of the 1200px panel in build.rs.
        let split = 1006. / 1200.;
        for (top, bottom, tint) in [(0., split, Color32::WHITE), (split, 1., wordmark)] {
            let uv = Rect::from_min_max(pos2(0., top), pos2(1., bottom));
            let target = Rect::from_min_max(
                rect.lerp_inside(uv.min.to_vec2()),
                rect.lerp_inside(uv.max.to_vec2()),
            );
            ui.painter().image(self.mascot.id(), target, uv, tint);
        }
    }

    fn welcome(&mut self, ui: &mut Ui) {
        let h = (ui.available_height() - 54.)
            .min(490.)
            .min(ui.available_width() * 0.6);
        ui.add_space((ui.available_height() - h) * 0.45);
        ui.horizontal(|ui|{
     ui.add_space(((ui.available_width()-h*0.66-435.)/2.).max(0.));
     self.welcome_art(ui, h);
     ui.add_space(22.);
     ui.allocate_ui_with_layout(vec2(ui.available_width().min(390.),h),Layout::top_down(Align::Min),|ui|{
       ui.add_space(h*0.15);
       ui.label(RichText::new(tr!("集計して、ファイルを軽く。","Smaller files, row by row.","汇总数据，精简文件。","집계로 파일을 가볍게.")).size((ui.available_width()/14.).clamp(16.,26.)).strong().color(colors(ui).accent));
       ui.add_space(10.);
       ui.label(tr!("CSV・TSV・TXT をここにドロップ。複数の列でまとめて、必要な集計だけを新しいファイルに保存できます。","Drop CSV, TSV or TXT files here. Group rows by one or more columns and save the totals in a new file.","将 CSV、TSV 或 TXT 拖到此处。按多列分组，将需要的汇总数据另存为新文件。","CSV, TSV 또는 TXT 파일을 여기에 놓으세요. 여러 열로 그룹화하고 필요한 집계만 새 파일에 저장합니다."));
       ui.add_space(18.);
       if ui.add(primary(Command::Open.title())).clicked(){self.dispatch(Command::Open)}
       if ui.button(Command::Folder.title()).clicked(){self.dispatch(Command::Folder)}
       if ui.button(Command::Sample.title()).clicked(){self.sample()}
     });
   });
    }
}

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        for tab in &mut self.tabs {
            tab.poll(ctx)
        }
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() && self.editor.is_none() {
            self.error.clear();
        }
        for file in dropped {
            if self.editor.is_some() {
                break;
            }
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
        if !self.error.is_empty() {
            TopBottomPanel::top("open_error")
                .frame(bar(c.alt))
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .small_button("×")
                            .on_hover_text(tr!("閉じる", "Dismiss", "关闭", "닫기"))
                            .clicked()
                        {
                            self.error.clear();
                        }
                        ui.colored_label(c.accent, &self.error);
                    });
                });
        }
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
                                    format_count(job.progress.rows.load(Ordering::Relaxed))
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
                        tab.status(ui, &self.patterns);
                    }
                });
            CentralPanel::default().frame(bar(c.paper)).show(ctx, |ui| {
                ui.push_id(self.active, |ui| {
                    if tab.view == Command::Columns || tab.source.is_none() {
                        ui.add_enabled_ui(tab.job.is_none(), |ui| {
                            if let Some(editor) = tab.columns(ui, &self.patterns) {
                                self.editor = Some(editor);
                            }
                        });
                    } else {
                        tab.results(ui);
                    }
                });
            });
        } else {
            CentralPanel::default()
                .frame(bar(c.surface))
                .show(ctx, |ui| self.welcome(ui));
        }
        self.show_editor(ctx);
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
