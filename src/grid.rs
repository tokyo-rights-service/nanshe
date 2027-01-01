//! Read-only previews. Column widths, scroll offset and selection are local
//! to a tab and a pane. Only paint cells intersecting the viewport.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Default)]
struct State {
    widths: BTreeMap<usize, f32>,
    anchor: usize,
    selected: Option<usize>,
}

impl State {
    fn select(&mut self, row: usize, extend: bool) {
        if !extend || self.selected.is_none() {
            self.anchor = row
        }
        self.selected = Some(row);
    }
    fn rows(&self) -> std::ops::Range<usize> {
        self.selected
            .map_or(0..0, |row| row.min(self.anchor)..row.max(self.anchor) + 1)
    }
    fn copy(&self, data: &[Row]) -> String {
        data.get(self.rows())
            .unwrap_or_default()
            .iter()
            .map(|row| row.join("\t"))
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn edges(&self, n: usize, default: f32) -> Vec<f32> {
        let mut edges = Vec::with_capacity(n + 1);
        edges.push(52.);
        for i in 0..n {
            edges.push(edges[i] + self.widths.get(&i).copied().unwrap_or(default))
        }
        edges
    }
}
pub(super) fn grid(ui: &mut Ui, preview: &Preview, keys: &[usize], height: f32, id: &str) {
    let c = colors(ui);
    let width = ui.available_width();
    let count = preview.headers.len();
    let col = ((width - 62.) / count.max(1) as f32).clamp(106., 230.);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height.max(60.)), Sense::hover());
    ui.painter()
        .rect_stroke(rect, 4., Stroke::new(1_f32, c.line), StrokeKind::Inside);
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(rect.shrink(1.)));
    child.spacing_mut().scroll = egui::style::ScrollStyle::solid();
    let state_id = child.make_persistent_id(("grid", &preview.headers));
    let mut state = ui
        .data_mut(|d| d.get_temp::<State>(state_id))
        .unwrap_or_default();
    let n = preview.rows.len();
    if state.rows().end > n {
        state.selected = None
    }
    let row_h = 27.;
    ScrollArea::both()
        .id_salt(id)
        .auto_shrink([false, false])
        .show_viewport(&mut child, |ui, view| {
            let origin = ui.min_rect().min;
            let edges = state.edges(count, col);
            let full = edges[count];
            ui.set_min_size(vec2(full, (n + 1) as f32 * row_h));
            let first = edges
                .partition_point(|&x| x <= view.left())
                .saturating_sub(1);
            let end = edges.partition_point(|&x| x < view.right()).min(count);
            let body = Rect::from_min_max(
                origin + vec2(0., view.top() + row_h),
                origin + vec2(full, view.bottom()),
            );
            let response = ui.interact(body, state_id, Sense::click());
            if response.clicked()
                && let Some(point) = response.interact_pointer_pos()
            {
                let row = ((point.y - origin.y) / row_h) as usize;
                if (1..=n).contains(&row) {
                    response.request_focus();
                    state.select(row - 1, ui.input(|i| i.modifiers.shift));
                }
            }
            if response.has_focus() && n > 0 {
                ui.input(|i| {
                    let current = state.selected.unwrap_or(0);
                    let row = if i.key_pressed(Key::ArrowUp) {
                        Some(current.saturating_sub(1))
                    } else if i.key_pressed(Key::ArrowDown) {
                        Some((current + 1).min(n - 1))
                    } else if i.key_pressed(Key::Home) {
                        Some(0)
                    } else if i.key_pressed(Key::End) {
                        Some(n - 1)
                    } else {
                        None
                    };
                    if let Some(row) = row {
                        state.select(row, i.modifiers.shift)
                    }
                    if i.modifiers.command && i.key_pressed(Key::A) {
                        state.select(0, false);
                        state.select(n - 1, true)
                    }
                    if i.key_pressed(Key::Escape) {
                        state.selected = None
                    }
                });
                if let Some(row) = state.selected {
                    if ui.input(|i| i.events.contains(&Event::Copy)) {
                        ui.ctx().copy_text(state.copy(&preview.rows))
                    }
                    if ui.input(|i| {
                        [Key::ArrowUp, Key::ArrowDown, Key::Home, Key::End]
                            .iter()
                            .any(|&k| i.key_pressed(k))
                    }) {
                        ui.scroll_to_rect(
                            Rect::from_min_size(
                                origin + vec2(view.left(), row as f32 * row_h),
                                vec2(1., 2. * row_h),
                            ),
                            None,
                        );
                    }
                }
            }
            let draw = |row: usize, y: f32, data: &[String]| {
                let p = ui.painter();
                let fill = if row == 0 {
                    c.strip
                } else if state.rows().contains(&(row - 1)) {
                    c.selected
                } else if row.is_multiple_of(2) {
                    c.alt
                } else {
                    c.paper
                };
                p.rect_filled(
                    Rect::from_min_size(origin + vec2(0., y), vec2(full, row_h)),
                    0.,
                    fill,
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
                for i in first..end {
                    let cell = Rect::from_min_size(
                        origin + vec2(edges[i], y),
                        vec2(edges[i + 1] - edges[i], row_h),
                    );
                    let key = row == 0 && keys.contains(&i);
                    if key {
                        p.rect_filled(cell, 0., c.selected);
                    }
                    p.vline(cell.left(), cell.y_range(), Stroke::new(1_f32, c.line));
                    let value = &data[i];
                    let text: String = value.chars().take(180).collect();
                    p.with_clip_rect(cell.shrink(4.)).text(
                        cell.left_center() + vec2(9., 0.),
                        Align2::LEFT_CENTER,
                        text.replace(['\n', '\r'], " "),
                        FontId::proportional(14.),
                        if key { c.accent } else { c.ink },
                    );
                    if ui.rect_contains_pointer(cell)
                        && (row == 0 || ui.rect_contains_pointer(body))
                    {
                        egui::show_tooltip_at_pointer(
                            ui.ctx(),
                            ui.layer_id(),
                            state_id.with((row, i)),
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
                draw(i + 1, y, row)
            }
            draw(0, view.top(), &preview.headers);
            for i in first..end {
                let x = origin.x + edges[i + 1];
                let grab = Rect::from_center_size(
                    pos2(x, origin.y + view.top() + row_h * 0.5),
                    vec2(8., row_h),
                );
                let r = ui
                    .interact(grab, state_id.with(i), Sense::click_and_drag())
                    .on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
                if r.dragged() || r.hovered() {
                    ui.painter()
                        .vline(x, grab.y_range(), Stroke::new(2_f32, c.accent));
                }
                if r.double_clicked() {
                    state.widths.remove(&i);
                } else if r.dragged()
                    && let Some(pt) = r.interact_pointer_pos()
                {
                    state
                        .widths
                        .insert(i, (pt.x - origin.x - edges[i]).clamp(64., 800.));
                }
            }
        });
    ui.data_mut(|d| d.insert_temp(state_id, state));
}

#[test]
fn selection_preserves_order_and_values_and_resize_only_changes_one_column() {
    let mut state = State::default();
    state.select(1, false);
    state.select(0, true);
    assert_eq!(
        state.copy(&[
            vec!["01".into(), "あ".into()],
            vec!["02".into(), "b".into()]
        ]),
        "01\tあ\n02\tb"
    );
    state.widths.insert(1, 240.);
    assert_eq!(state.edges(3, 100.), [52., 152., 392., 492.]);
}
