//! Column-oriented setup and the two-pane comparison workspace.
use super::*;
use crate::patterns::{Pattern, Patterns};

#[path = "editors.rs"]
mod editors;
pub(super) use editors::{Editor, pattern_list};

fn format_bytes(bytes: u64) -> String {
    let mut digits = format_count(bytes);
    digits.push_str(" B");
    digits
}

#[test]
fn byte_labels_group_digits_from_the_right() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(999), "999 B");
    assert_eq!(format_bytes(1_000), "1,000 B");
    assert_eq!(format_bytes(123_456), "123,456 B");
    assert_eq!(format_bytes(1_234_567), "1,234,567 B");
    assert_eq!(format_bytes(u64::MAX), "18,446,744,073,709,551,615 B");
}

impl Tab {
    pub(super) fn map_patterns(&mut self, patterns: &Patterns) {
        self.mapped = patterns
            .items
            .iter()
            .map(|p| self.source.as_ref().and_then(|s| p.apply(s)))
            .collect();
    }

    fn current_pattern(&self, patterns: &Patterns) -> Option<usize> {
        let name = self.pattern_name.as_deref()?;
        patterns
            .items
            .iter()
            .zip(&self.mapped)
            .position(|(p, plan)| p.name == name && plan.as_ref() == Some(&self.plan))
    }

    pub(super) fn status(&self, ui: &mut Ui, patterns: &Patterns) {
        let Some(src) = &self.source else { return };
        ui.horizontal(|ui| {
            let c = colors(ui);
            if let Some(report) = &self.report {
                let delta = 100. * (report.bytes as f64 / src.bytes as f64 - 1.);
                ui.strong(format!(
                    "{}   {} → {}",
                    tr!("行数", "Rows", "行数", "행 수"),
                    format_count(report.count),
                    format_count(report.groups as u64)
                ));
                ui.separator();
                ui.label(format!(
                    "{} → {}",
                    format_bytes(src.bytes),
                    format_bytes(report.bytes)
                ));
                ui.colored_label(
                    if delta <= 0. { c.green } else { c.accent },
                    format!("{delta:+.1}%"),
                );
            } else {
                ui.label(format!(
                    "{}  ·  {}  ·  {} {}",
                    format_bytes(src.bytes),
                    self.options.encoding.name(),
                    tr!(
                        "プレビュー上限",
                        "Preview limit",
                        "预览上限",
                        "미리보기 한도"
                    ),
                    format_count(LIMIT as u64)
                ));
            }
            ui.separator();
            if let Some(i) = self.current_pattern(patterns) {
                let p = &patterns.items[i];
                let kind = if p.auto {
                    tr!("自動適用", "Auto", "自动应用", "자동 적용")
                } else {
                    tr!("適用中", "Applied", "已应用", "적용됨")
                };
                ui.add(
                    Label::new(RichText::new(format!("{kind} · {}", p.name)).color(c.green))
                        .truncate(),
                )
                .on_hover_text(&p.name);
            } else {
                ui.add(
                    Label::new(
                        RichText::new(tr!(
                            "集計・保存は全行が対象です",
                            "Aggregation and export include all rows",
                            "汇总和保存包含所有行",
                            "집계 및 저장은 모든 행을 포함합니다"
                        ))
                        .color(c.muted),
                    )
                    .truncate(),
                );
            }
        });
    }

    fn import_bar(&mut self, ui: &mut Ui, patterns: &Patterns) {
        let previous = self.options;
        let mut reload = false;
        ui.horizontal_wrapped(|ui| {
            format_picker(ui, &mut self.options.format);
            ComboBox::from_id_salt("encoding")
                .width(105.)
                .selected_text(self.options.encoding.name())
                .show_ui(ui, |ui| {
                    for e in [UTF_8, SHIFT_JIS, GBK, EUC_KR] {
                        ui.selectable_value(&mut self.options.encoding, e, e.name());
                    }
                });
            ui.checkbox(
                &mut self.options.header,
                tr!(
                    "先頭行を列名にする",
                    "First row as headers",
                    "首行为列名",
                    "첫 행을 열 이름으로"
                ),
            );
            reload = ui.button(Command::Reload.title()).clicked();
        });
        if reload || previous != self.options {
            self.reload(patterns)
        }
    }

    pub(super) fn columns(&mut self, ui: &mut Ui, patterns: &Patterns) -> Option<Editor> {
        self.import_bar(ui, patterns);
        ui.separator();
        let src = self.source.clone()?;
        let preview = &src.preview;
        let names = &preview.headers;
        let mut editor = None;
        ui.horizontal(|ui| {
            title(ui, "list", Command::Columns.title());
            ui.weak(format!(
                "{} {}",
                names.len(),
                tr!("列", "columns", "列", "열")
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(
                        !self.plan.is_empty(),
                        Button::new(
                            RichText::new(Command::Register.title()).color(colors(ui).accent),
                        ),
                    )
                    .clicked()
                {
                    editor = Some(Editor::register(self));
                }
                if ui.button(Command::PatternsList.title()).clicked() {
                    editor = Some(Editor::List)
                }
            });
        });
        if let Some(query) = &mut self.search {
            let close = ui
                .horizontal(|ui| {
                    let r = ui.add(
                        TextEdit::singleline(query)
                            .desired_width(ui.available_width() - 42.)
                            .hint_text(Command::Find.title()),
                    );
                    if self.focus_search {
                        r.request_focus();
                        self.focus_search = false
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
        let before = self.plan.clone();
        let filter = self.search.as_deref().unwrap_or("").to_lowercase();
        let found: Vec<_> = if filter.is_empty() {
            vec![]
        } else {
            names
                .iter()
                .enumerate()
                .filter_map(|(i, c)| c.to_lowercase().contains(&filter).then_some(i))
                .collect()
        };
        let count = if filter.is_empty() {
            names.len()
        } else {
            found.len()
        };
        let sizes = Widths::new(ui.available_width());
        ui.add_space(3.);
        let (head, _) = ui.allocate_exact_size(vec2(sizes.width, 34.), Sense::hover());
        let c = colors(ui);
        sizes.paint(ui, head, c.strip);
        let mut labels = vec![
            if self.options.header {
                tr!("列名", "Column", "列名", "열 이름")
            } else {
                tr!("列番号", "Column no.", "列号", "열 번호")
            }
            .to_owned(),
        ];
        labels.extend((1..=sizes.samples).map(|i| match i18n::language() {
            i18n::Language::Ja => format!("{i}件目"),
            i18n::Language::En => format!("Row {i}"),
            i18n::Language::Zh => format!("第 {i} 行"),
            i18n::Language::Ko => format!("{i}행"),
        }));
        labels.push(tr!("グループキー", "Group key", "分组列", "그룹 키").into());
        labels.push(tr!("集計方法", "Metrics", "统计方式", "집계 방식").into());
        for (i, label) in labels.iter().enumerate() {
            cell_text(ui, sizes.cell(head, i), label, c.ink, true);
        }
        let space = (ui.available_height() - 73.).max(64.);
        let mut clicked = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            ui.spacing_mut().scroll = egui::style::ScrollStyle::thin();
            ScrollArea::vertical()
                .id_salt(("columns", &filter))
                .max_height(space)
                .auto_shrink([false, false])
                .show_rows(ui, 43., count, |ui, range| {
                    for row in range {
                        let i = if filter.is_empty() { row } else { found[row] };
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(sizes.width, 43.), Sense::hover());
                        ui.push_id(("column", i), |ui| {
                            if sizes.row(ui, rect, i, preview, &mut self.plan, row % 2 == 1) {
                                clicked = Some(i)
                            }
                        });
                    }
                });
        });
        if let Some(i) = clicked {
            editor = Some(Editor::methods(self, i))
        }
        ui.horizontal(|ui| {
            let idx = self.plan.metrics.iter().position(|m| m.op == Op::Rows);
            let mut checked = idx.is_some();
            if ui
                .checkbox(
                    &mut checked,
                    tr!("行数を追加", "Add row count", "添加行数", "행 수 추가"),
                )
                .changed()
            {
                if let Some(i) = idx {
                    self.plan.metrics.remove(i);
                } else {
                    self.plan.metrics.push(Metric::new(0, Op::Rows))
                }
            }
            if let Some(m) = self.plan.metrics.iter_mut().find(|m| m.op == Op::Rows) {
                ui.add(
                    TextEdit::singleline(&mut m.alias)
                        .desired_width(92.)
                        .hint_text("rows"),
                )
                .on_hover_text(tr!(
                    "出力名",
                    "Output name",
                    "输出列名",
                    "출력 이름"
                ));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.weak("UTF-8");
                ui.selectable_value(&mut self.plan.output, Format::Tsv, "TSV");
                ui.selectable_value(&mut self.plan.output, Format::Csv, "CSV");
                ui.label(tr!("出力形式", "Output", "输出格式", "출력 형식"));
            });
        });
        ui.horizontal(|ui| {
            title(ui, "key", tr!("キー順", "Key order", "分组顺序", "키 순서"));
            let order = key_order(&self.plan, names);
            let w = (ui.available_width() - 150.).max(55.);
            ui.allocate_ui_with_layout(vec2(w, 23.), Layout::left_to_right(Align::Center), |ui| {
                ui.add(Label::new(&order).truncate()).on_hover_text(order);
            });
            ui.separator();
            title(ui, "sigma", tr!("集計", "Metrics", "统计", "집계"));
            ui.label(self.plan.metrics.len().to_string());
        });
        self.changed(before);
        editor
    }

    pub(super) fn results(&mut self, ui: &mut Ui) {
        let Some(src) = &self.source else { return };
        let split = self.view == Command::Split && self.report.is_some();
        let height = (ui.available_height() - 40.).max(0.);
        let mut upper = height;
        if split {
            let y = ui.cursor().top();
            let id = ui.make_persistent_id("comparison");
            if let Some(r) = ui.ctx().read_response(id)
                && (r.dragged() || r.drag_stopped())
                && let Some(p) = r.interact_pointer_pos()
            {
                self.split = ((p.y - y) / height.max(1.)).clamp(0.15, 0.85);
            }
            let min = 105_f32.min(height / 2.);
            upper = (height * self.split).clamp(min, height - min);
        }
        if self.view != Command::Output {
            ui.horizontal(|ui| {
                title(ui, "table-2", Command::Input.title());
                ui.weak(format!("Before   ·   {}", format_bytes(src.bytes)));
            });
            grid(ui, &src.preview, &self.plan.keys, upper - 34., "input");
        }
        if split {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.), Sense::hover());
            let handle = ui
                .interact(rect, ui.make_persistent_id("comparison"), Sense::drag())
                .on_hover_and_drag_cursor(CursorIcon::ResizeVertical);
            let c = colors(ui);
            ui.painter().rect_filled(
                rect,
                2.,
                if handle.dragged() || handle.hovered() {
                    c.selected
                } else {
                    c.strip
                },
            );
            ui.painter().rect_filled(
                Rect::from_center_size(rect.center(), vec2(42., 3.)),
                2.,
                c.muted,
            );
        }
        if self.view != Command::Input
            && let Some(report) = &self.report
        {
            ui.horizontal(|ui| {
                title(ui, "summary", Command::Output.title());
                ui.weak(format!(
                    "After   ·   {}   ·   UTF-8 / {}",
                    format_bytes(report.bytes),
                    self.plan.output.ext().to_uppercase()
                ));
            });
            grid(
                ui,
                &report.preview,
                &(0..self.plan.keys.len()).collect::<Vec<_>>(),
                ui.available_height() - 39.,
                "result",
            );
        }
        ui.horizontal(|ui| {
            if ui
                .button(tr!(
                    "← 列設定に戻る",
                    "← Back to columns",
                    "← 返回列设置",
                    "← 열 설정으로"
                ))
                .clicked()
            {
                self.view = Command::Columns
            }
            let order = key_order(&self.plan, &src.preview.headers);
            ui.add(Label::new(&order).truncate()).on_hover_text(order);
        });
    }
}

fn key_order(plan: &Plan, names: &[String]) -> String {
    if plan.keys.is_empty() {
        tr!("全体", "Grand total", "整体", "전체").into()
    } else {
        plan.keys
            .iter()
            .map(|i| names[*i].as_str())
            .collect::<Vec<_>>()
            .join(" → ")
    }
}

struct Widths {
    width: f32,
    samples: usize,
    edges: Vec<f32>,
}
impl Widths {
    fn new(available: f32) -> Self {
        let width = available - 9.;
        let name = (width * 0.18).clamp(110., 240.);
        let method = (width * 0.235).clamp(145., 300.);
        let key = 112.;
        let remaining = width - name - key - method;
        let samples = if remaining < 230. { 2 } else { 3 };
        let mut edges = vec![0., name];
        edges.extend((1..=samples).map(|i| name + remaining * (i as f32 / samples as f32)));
        edges.extend([width - method, width]);
        Self {
            width,
            samples,
            edges,
        }
    }
    fn cell(&self, rect: Rect, i: usize) -> Rect {
        Rect::from_x_y_ranges(
            rect.left() + self.edges[i]..=rect.left() + self.edges[i + 1],
            rect.y_range(),
        )
    }
    fn paint(&self, ui: &Ui, rect: Rect, fill: Color32) {
        let pen = ui.painter();
        let stroke = Stroke::new(1_f32, colors(ui).line);
        pen.rect_filled(rect, 0., fill);
        for edge in &self.edges {
            pen.vline(rect.left() + edge, rect.y_range(), stroke);
        }
        pen.hline(rect.x_range(), rect.bottom(), stroke);
    }
    fn row(
        &self,
        ui: &mut Ui,
        rect: Rect,
        i: usize,
        preview: &Preview,
        plan: &mut Plan,
        odd: bool,
    ) -> bool {
        let c = colors(ui);
        let rank = plan.keys.iter().position(|&k| k == i);
        self.paint(ui, rect, if odd { c.alt } else { c.paper });
        let name = self.cell(rect, 0);
        if rank.is_some() {
            ui.painter().rect_filled(name.shrink(1.), 0., c.surface);
            ui.painter().vline(
                name.left() + 2.,
                name.y_range(),
                Stroke::new(3_f32, c.accent),
            );
        }
        cell_text(
            ui,
            name,
            &preview.headers[i],
            if rank.is_some() { c.accent } else { c.ink },
            true,
        );
        for j in 0..self.samples {
            if let Some(row) = preview.rows.get(j) {
                cell_text(ui, self.cell(rect, j + 1), &row[i], c.ink, false);
            }
        }
        let key = self.cell(rect, self.samples + 1);
        let mut selected = rank.is_some();
        let has = plan.has_metric(i);
        let mut checkbox = ui.new_child(
            UiBuilder::new()
                .max_rect(key)
                .layout(Layout::centered_and_justified(Direction::LeftToRight)),
        );
        let label = rank.map_or_else(String::new, |k| (k + 1).to_string());
        let r = checkbox.add_enabled(
            !has,
            Checkbox::new(&mut selected, RichText::new(label).color(c.accent).strong()),
        );
        if r.changed() {
            if selected {
                plan.keys.push(i)
            } else {
                plan.keys.retain(|&k| k != i)
            }
        }
        r.on_disabled_hover_text(tr!(
            "先に集計方法を解除してください",
            "Clear metrics first",
            "请先清除统计方式",
            "먼저 집계 방식을 해제하세요"
        ));
        let cell = self.cell(rect, self.samples + 2).shrink2(vec2(8., 6.));
        if selected {
            icons::paint(
                ui,
                Rect::from_center_size(cell.right_center() - vec2(13., 0.), vec2(14., 14.)),
                "lock",
                c.muted,
            );
            cell_text(
                ui,
                cell,
                tr!("設定不可", "Unavailable", "不可用", "설정 불가"),
                c.muted,
                false,
            );
            return false;
        }
        let text = if has {
            plan.metrics
                .iter()
                .filter(|m| m.col == i && m.op != Op::Rows)
                .map(|m| m.op.label())
                .collect::<Vec<_>>()
                .join(" · ")
        } else {
            tr!("未設定", "Not set", "未设置", "미설정").into()
        };
        let r = ui
            .interact(cell, ui.id().with("method"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        ui.painter().rect(
            cell,
            5.,
            if r.hovered() || r.has_focus() {
                c.selected
            } else if has {
                c.surface
            } else {
                c.paper
            },
            Stroke::new(
                1_f32,
                if has || r.has_focus() {
                    c.accent.gamma_multiply(0.6)
                } else {
                    c.line
                },
            ),
            StrokeKind::Inside,
        );
        cell_text(
            ui,
            cell.with_max_x(cell.right() - 20.),
            &text,
            if has { c.accent } else { c.muted },
            has,
        );
        icons::paint(
            ui,
            Rect::from_center_size(cell.right_center() - vec2(15., 0.), vec2(14., 14.)),
            "chevron-down",
            c.muted,
        );
        r.on_hover_text(text).clicked()
    }
}
fn cell_text(ui: &Ui, rect: Rect, value: &str, color: Color32, strong: bool) {
    let text = value
        .chars()
        .take(100)
        .collect::<String>()
        .replace(['\n', '\r', '\t'], " ");
    let cell = rect.shrink2(vec2(9., 0.));
    let mut job = egui::text::LayoutJob::simple_singleline(
        text,
        FontId::proportional(if strong { 14. } else { 13. }),
        color,
    );
    job.wrap.max_width = cell.width().max(0.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    if galley.elided && ui.rect_contains_pointer(rect) {
        egui::show_tooltip_at_pointer(ui.ctx(), ui.layer_id(), ui.id().with("cell"), |ui| {
            ui.label(value.chars().take(2048).collect::<String>());
        });
    }
    ui.painter().with_clip_rect(cell).galley(
        cell.left_center() - vec2(0., galley.size().y / 2.),
        galley,
        color,
    );
}
