use crate::{
    aggregate::{Metric, Op},
    fonts::setup_fonts,
    i18n::{self, Languages},
    patterns::Patterns,
    table::*,
};
use eframe::egui::{self, *};
use encoding_rs::{EUC_KR, GBK, SHIFT_JIS, UTF_8};
use std::{path::PathBuf, sync::atomic::Ordering, time::Duration};

#[path = "chrome.rs"]
mod chrome;
#[path = "columns.rs"]
mod columns;
use columns::Editor;
#[path = "folders.rs"]
mod folders;
#[path = "icons.rs"]
mod icons;
use crate::{commands::Command, session::Tab};
use chrome::Chrome;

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

// Neutral surfaces keep the brand artwork distinct from interactive controls.
const BLUE: Color32 = Color32::from_rgb(0, 99, 206);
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
            ink: rgb(245, 245, 247),
            accent: rgb(112, 183, 255),
            muted: rgb(188, 188, 194),
            surface: rgb(41, 41, 44),
            strip: rgb(52, 52, 55),
            paper: rgb(30, 30, 32),
            line: rgb(69, 69, 72),
            alt: rgb(37, 37, 39),
            selected: rgb(38, 63, 96),
            green: rgb(114, 226, 181),
        }
    } else {
        Colors {
            ink: rgb(29, 29, 31),
            accent: BLUE,
            muted: rgb(98, 98, 105),
            surface: rgb(245, 245, 247),
            strip: rgb(233, 233, 237),
            paper: Color32::WHITE,
            line: rgb(216, 216, 222),
            alt: rgb(247, 248, 250),
            selected: rgb(224, 236, 255),
            green: rgb(17, 108, 75),
        }
    }
}

fn primary(text: &str) -> Button<'_> {
    Button::new(RichText::new(text).color(Color32::WHITE).strong())
        .fill(BLUE)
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

impl Tab {
    fn start(&mut self, save: bool) {
        if save {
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
            self.launch(Some(path));
        } else {
            self.launch(None);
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
                s.visuals.window_corner_radius = 13.into();
                s.visuals.menu_corner_radius = 9.into();
                s.visuals.widgets.inactive.corner_radius = 7.into();
                s.visuals.widgets.hovered.corner_radius = 7.into();
                s.visuals.widgets.active.corner_radius = 7.into();
                s.visuals.widgets.active.weak_bg_fill = c.selected;
                s.visuals.widgets.active.bg_stroke = Stroke::new(1_f32, c.accent);
                s.spacing.interact_size.y = 26.;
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
            dialog = dialog.add_filter(
                tr!("すべてのファイル", "All files", "所有文件", "모든 파일"),
                &["*"],
            );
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
        match Tab::sample(&self.patterns) {
            Ok(tab) => {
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
        let h = (ui.available_height() - 40.)
            .min(390.)
            .min(ui.available_width() * 0.56);
        let w = (ui.available_width() - h * 0.66 - 32.).min(325.);
        ui.add_space(((ui.available_height() - h) * 0.45).max(0.));
        let heading = tr!(
            "集計して、ファイルを軽く。",
            "Smaller files, row by row.",
            "汇总数据，精简文件。",
            "집계로 파일을 가볍게."
        );
        let intro = tr!(
            "CSV・TSV・TXT をここにドロップ。必要な列をまとめて、新しいファイルに保存できます。",
            "Drop CSV, TSV or TXT files here. Group rows and save a new summary file.",
            "拖入 CSV、TSV 或 TXT 文件，将汇总结果另存为新文件。",
            "CSV, TSV 또는 TXT 파일을 놓고 집계 결과를 새 파일에 저장하세요."
        );
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - h * 0.66 - w - 32.) / 2.).max(0.));
            self.welcome_art(ui, h);
            ui.add_space(18.);
            ui.allocate_ui_with_layout(vec2(w, h), Layout::top_down(Align::Min), |ui| {
                ui.add_space((h - 240.).max(0.) / 2.);
                ui.label(
                    RichText::new(heading)
                        .size((w / 14.).clamp(16., 23.))
                        .strong(),
                );
                ui.add_space(5.);
                ui.colored_label(colors(ui).muted, intro);
                ui.add_space(12.);
                for command in [Command::Open, Command::Folder, Command::Sample] {
                    let button = if command == Command::Open {
                        primary(command.title())
                    } else {
                        Button::new(command.title()).fill(colors(ui).paper)
                    };
                    if ui
                        .add_sized([w, 34.], button.corner_radius(10.))
                        .on_hover_text(command.hint())
                        .clicked()
                    {
                        self.dispatch(command)
                    }
                }
            });
        });
    }
}

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        for tab in &mut self.tabs {
            tab.poll();
            if tab.job.is_some() {
                ctx.request_repaint_after(Duration::from_millis(75));
            }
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
                ui.push_id(Id::new((&tab.path, tab.copy_number)), |ui| {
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

#[path = "grid.rs"]
mod preview_grid;
use preview_grid::grid;
