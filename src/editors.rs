use super::*;

pub(crate) enum Editor {
    Methods {
        col: usize,
        numeric: bool,
        metrics: Vec<Metric>,
    },
    Register {
        name: String,
        auto: bool,
        focus: bool,
    },
    List,
    Delete(usize),
}
pub(crate) enum Action {
    Apply(usize),
    Delete(usize),
}

impl Editor {
    pub(crate) fn methods(tab: &Tab, col: usize) -> Self {
        let numeric = tab
            .source
            .as_ref()
            .unwrap()
            .preview
            .rows
            .iter()
            .all(|r| r[col].is_empty() || crate::aggregate::parse(&r[col]).is_ok());
        Self::Methods {
            col,
            numeric,
            metrics: tab
                .plan
                .metrics
                .iter()
                .filter(|m| m.op != Op::Rows && m.col == col)
                .cloned()
                .collect(),
        }
    }
    pub(crate) fn register(tab: &Tab) -> Self {
        let names = &tab.source.as_ref().unwrap().preview.headers;
        let name = key_order(&tab.plan, names).chars().take(60).collect();
        Self::Register {
            name,
            auto: true,
            focus: true,
        }
    }
}

pub(crate) fn pattern_list(ui: &mut Ui, patterns: &Patterns, tab: Option<&Tab>) -> Option<Action> {
    let mut action = None;
    let height = (ui.available_height() * 0.34)
        .min(210.)
        .min(83. + patterns.items.len() as f32 * 31.);
    TopBottomPanel::bottom("saved_patterns")
        .exact_height(height)
        .resizable(false)
        .frame(Frame::new().fill(colors(ui).surface).inner_margin(8))
        .show_inside(ui, |ui| {
            ui.horizontal(|ui| title(ui, "bookmark", Command::PatternsList.title()));
            action = list(ui, patterns, tab);
        });
    action
}

fn list(ui: &mut Ui, patterns: &Patterns, tab: Option<&Tab>) -> Option<Action> {
    let mut action = None;
    let current = tab.and_then(|t| t.current_pattern(patterns));
    if patterns.items.is_empty() {
        ui.weak(tr!(
            "未登録",
            "No patterns yet",
            "暂无模式",
            "등록된 패턴 없음"
        ));
    }
    ScrollArea::vertical()
        .id_salt("patterns")
        .max_height(310.)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (i, p) in patterns.items.iter().enumerate() {
                let can_apply = tab.is_some_and(|t| {
                    t.job.is_none() && t.mapped.get(i).is_some_and(Option::is_some)
                });
                ui.horizontal(|ui| {
                    let name = if p.auto {
                        format!("{} · {}", tr!("自動", "Auto", "自动", "자동"), p.name)
                    } else {
                        p.name.clone()
                    };
                    let selected = current == Some(i);
                    ui.add_enabled_ui(can_apply, |ui| {
                        let button = Button::new(name)
                            .frame(selected)
                            .selected(selected)
                            .truncate();
                        if ui
                            .add_sized([(ui.available_width() - 38.).max(50.), 26.], button)
                            .on_hover_text(&p.name)
                            .on_disabled_hover_text(tr!(
                                "一致する列構成のファイルを開いてください",
                                "Open a file with matching columns",
                                "请打开列结构相同的文件",
                                "같은 열 구성의 파일을 여세요"
                            ))
                            .clicked()
                        {
                            action = Some(Action::Apply(i))
                        }
                    });
                    if ui
                        .small_button("×")
                        .on_hover_text(tr!(
                            "パターンを削除",
                            "Delete pattern",
                            "删除模式",
                            "패턴 삭제"
                        ))
                        .clicked()
                    {
                        action = Some(Action::Delete(i))
                    }
                });
            }
        });
    action
}

impl Desktop {
    pub(crate) fn pattern_action(&mut self, action: Action) {
        match action {
            Action::Apply(i) => {
                if let Some(tab) = self.tabs.get_mut(self.active)
                    && tab.job.is_none()
                    && let Some(Some(plan)) = tab.mapped.get(i)
                {
                    tab.pattern_name = Some(self.patterns.items[i].name.clone());
                    let before = std::mem::replace(&mut tab.plan, plan.clone());
                    tab.changed(before);
                    tab.view = Command::Columns;
                }
            }
            Action::Delete(i) => self.editor = Some(Editor::Delete(i)),
        }
    }

    fn update_patterns(&mut self, result: anyhow::Result<()>) {
        if let Err(e) = result {
            self.error = format!(
                "{} · {e:#}",
                tr!(
                    "パターンを保存できません",
                    "Could not save patterns",
                    "无法保存模式",
                    "패턴을 저장할 수 없습니다"
                )
            );
            return;
        }
        for tab in &mut self.tabs {
            tab.map_patterns(&self.patterns)
        }
        self.error.clear();
    }

    pub(crate) fn show_editor(&mut self, ctx: &Context) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };
        let mut done = false;
        let mut cancel = false;
        let mut action = None;
        let modal =
            Modal::new(Id::new(("plan_editor", std::mem::discriminant(&editor)))).show(ctx, |ui| {
                ui.set_width(if matches!(editor, Editor::Methods { .. }) {
                    636.
                } else {
                    430.
                });
                let mut enabled = true;
                let label = match &mut editor {
                    Editor::Methods {
                        col,
                        metrics,
                        numeric,
                    } => {
                        let t = &self.tabs[self.active];
                        let names = &t.source.as_ref().unwrap().preview.headers;
                        ui.horizontal(|ui| {
                            title(
                                ui,
                                "sigma",
                                tr!(
                                    "集計方法（複数選択可）",
                                    "Metrics (select multiple)",
                                    "统计方式（可多选）",
                                    "집계 방식 (복수 선택 가능)"
                                ),
                            )
                        });
                        methods(ui, *col, names, metrics, *numeric);
                        tr!("適用", "Apply", "应用", "적용")
                    }
                    Editor::Register { name, auto, focus } => {
                        let t = &self.tabs[self.active];
                        ui.horizontal(|ui| title(ui, "bookmark", Command::Register.title()));
                        ui.separator();
                        ui.label(tr!("パターン名", "Pattern name", "模式名称", "패턴 이름"));
                        let mut response = TextEdit::singleline(name)
                            .char_limit(80)
                            .desired_width(f32::INFINITY)
                            .show(ui);
                        if *focus {
                            response.response.request_focus();
                            response.state.cursor.set_char_range(Some(
                                egui::text::CCursorRange::two(
                                    egui::text::CCursor::new(0),
                                    egui::text::CCursor::new(name.chars().count()),
                                ),
                            ));
                            response.state.store(ui.ctx(), response.response.id);
                            *focus = false;
                        }
                        let names = &t.source.as_ref().unwrap().preview.headers;
                        let key = key_order(&t.plan, names);
                        let metrics = t
                            .plan
                            .metrics
                            .iter()
                            .map(|m| m.name(names))
                            .collect::<Vec<_>>()
                            .join(", ");
                        Frame::new()
                            .fill(colors(ui).surface)
                            .inner_margin(10)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    if t.source.as_ref().unwrap().original_headers.is_some() {
                                        tr!(
                                            "空欄・重複があるため列順も照合",
                                            "Blank or duplicate headers · order must match",
                                            "有空列名或重复列名，列顺序必须相同",
                                            "빈 열 이름 또는 중복된 이름 · 순서 일치 필요"
                                        )
                                    } else if t.options.header {
                                        tr!(
                                            "列名が一致（順不同）",
                                            "Same column names in any order",
                                            "列名一致（顺序不限）",
                                            "열 이름 일치 (순서 무관)"
                                        )
                                    } else {
                                        tr!(
                                            "列名なし・列数と位置で照合",
                                            "No headers · match by count and position",
                                            "无列名 · 按列数和位置匹配",
                                            "열 이름 없음 · 열 개수와 위치로 일치"
                                        )
                                    },
                                );
                                ui.add(
                                    Label::new(format!(
                                        "{}   {key}",
                                        tr!("キー順", "Keys", "分组顺序", "키 순서")
                                    ))
                                    .truncate(),
                                )
                                .on_hover_text(key);
                                ui.add(
                                    Label::new(format!(
                                        "{}   {metrics}",
                                        tr!("出力列", "Output columns", "输出列", "출력 열")
                                    ))
                                    .truncate(),
                                )
                                .on_hover_text(metrics);
                                ui.weak(format!(
                                    "{} {}   ·   {}   ·   UTF-8",
                                    names.len(),
                                    tr!("列", "columns", "列", "열"),
                                    t.plan.output.ext().to_uppercase()
                                ));
                            });
                        ui.checkbox(
                            auto,
                            tr!(
                                "同じ列構成のファイルに自動適用",
                                "Apply automatically to matching files",
                                "自动应用于列结构相同的文件",
                                "동일한 열 구성에 자동 적용"
                            ),
                        );
                        if *auto
                            && let Some((p, _)) = self
                                .patterns
                                .items
                                .iter()
                                .zip(&t.mapped)
                                .find(|(p, m)| p.auto && m.is_some())
                        {
                            ui.weak(format!(
                                "{} · {}",
                                tr!(
                                    "自動適用を切り替えます",
                                    "Replaces automatic selection",
                                    "将替换自动应用的模式",
                                    "자동 적용 변경"
                                ),
                                p.name
                            ));
                        }
                        enabled = !name.trim().is_empty();
                        if self.patterns.items.iter().any(|p| p.name == name.trim()) {
                            enabled = false;
                            ui.colored_label(
                                colors(ui).accent,
                                tr!(
                                    "同名のパターンがあります",
                                    "Name already exists",
                                    "模式名称已存在",
                                    "이미 있는 이름입니다"
                                ),
                            );
                        }
                        if let Err(e) = t.plan.headers(names) {
                            enabled = false;
                            ui.colored_label(colors(ui).accent, e.to_string());
                        }
                        tr!("登録する", "Register", "注册", "등록")
                    }
                    Editor::List => {
                        ui.horizontal(|ui| title(ui, "bookmark", Command::PatternsList.title()));
                        ui.separator();
                        action = list(ui, &self.patterns, self.tabs.get(self.active));
                        tr!("閉じる", "Close", "关闭", "닫기")
                    }
                    Editor::Delete(i) => {
                        ui.horizontal(|ui| {
                            title(
                                ui,
                                "bookmark",
                                tr!(
                                    "パターンを削除しますか？",
                                    "Delete this pattern?",
                                    "删除此模式？",
                                    "패턴을 삭제할까요?"
                                ),
                            )
                        });
                        ui.label(&self.patterns.items[*i].name);
                        tr!("削除", "Delete", "删除", "삭제")
                    }
                };
                ui.separator();
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 32.),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        done = ui.add_enabled(enabled, primary(label)).clicked();
                        if !matches!(editor, Editor::List) {
                            cancel = ui
                                .button(tr!("キャンセル", "Cancel", "取消", "취소"))
                                .clicked();
                        }
                        if let Editor::Methods { metrics, .. } = &mut editor
                            && ui
                                .button(tr!(
                                    "未設定に戻す",
                                    "Clear selection",
                                    "清除选择",
                                    "선택 해제"
                                ))
                                .clicked()
                        {
                            metrics.clear();
                        }
                    },
                );
            });
        if let Some(action) = action {
            self.pattern_action(action);
            return;
        }
        if cancel || modal.should_close() {
            return;
        }
        if !done {
            self.editor = Some(editor);
            return;
        }
        match editor {
            Editor::Methods { col, metrics, .. } => {
                self.tabs[self.active].set_metrics(col, metrics)
            }
            Editor::Register { name, auto, .. } => {
                let t = &self.tabs[self.active];
                let p = Pattern::new(&name, auto, t.source.as_ref().unwrap(), &t.plan);
                let result = self.patterns.register(self.languages.config_dir(), p);
                if result.is_ok() {
                    self.tabs[self.active].pattern_name = Some(name.trim().to_owned());
                }
                self.update_patterns(result);
            }
            Editor::Delete(i) => {
                let name = self.patterns.items[i].name.clone();
                let result = self.patterns.remove(self.languages.config_dir(), i);
                if result.is_ok() {
                    for tab in &mut self.tabs {
                        if tab.pattern_name.as_ref() == Some(&name) {
                            tab.pattern_name = None
                        }
                    }
                }
                self.update_patterns(result);
            }
            Editor::List => {}
        }
    }
}

impl Tab {
    // Keep the relative order of existing output fields, even if the columns
    // in a newly opened source file are in a different order.
    fn set_metrics(&mut self, col: usize, metrics: Vec<Metric>) {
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

fn methods(ui: &mut Ui, col: usize, names: &[String], metrics: &mut Vec<Metric>, numeric: bool) {
    ui.add(Label::new(RichText::new(&names[col]).strong()).truncate())
        .on_hover_text(&names[col]);
    ui.separator();
    ScrollArea::vertical()
        .max_height((ui.ctx().screen_rect().height() - 185.).min(390.))
        .auto_shrink([false, false])
        .id_salt(("methods", col))
        .show(ui, |ui| {
            let w = (ui.available_width() - 22.) / 3.;
            let choices = Op::ALL
                .iter()
                .copied()
                .filter(|op| *op != Op::Rows)
                .collect::<Vec<_>>();
            for row in choices.chunks(3) {
                ui.horizontal(|ui| {
                    for &op in row {
                        let mut checked = metrics.iter().any(|m| m.op == op);
                        if ui
                            .allocate_ui_with_layout(
                                vec2(w, 27.),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.set_width(w);
                                    let allowed = checked || numeric || !op.requires_number();
                                    ui.add_enabled(allowed, Checkbox::new(&mut checked, op.label()))
                                        .on_disabled_hover_text(tr!(
                                            "数値以外の値があります",
                                            "The preview contains non-numeric values",
                                            "预览中包含非数字值",
                                            "미리보기에 숫자가 아닌 값이 있습니다"
                                        ))
                                        .changed()
                                },
                            )
                            .inner
                        {
                            if checked {
                                metrics.push(Metric::new(col, op))
                            } else {
                                metrics.retain(|m| m.op != op)
                            }
                        }
                    }
                });
            }
            if !metrics.is_empty() {
                ui.separator();
            }
            let mut add = None;
            let mut remove = None;
            for (i, m) in metrics.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(m.op.label());
                        if m.op == Op::Percentile {
                            ui.add(DragValue::new(&mut m.percentile).range(0..=100).suffix("%"));
                        }
                        if matches!(m.op, Op::Join | Op::Unique) {
                            ui.add(
                                TextEdit::singleline(&mut m.separator)
                                    .desired_width(65.)
                                    .hint_text(tr!("区切り", "Separator", "分隔符", "구분자")),
                            );
                        }
                        let hint = m.name(names);
                        ui.weak(tr!("出力名", "Output name", "输出列名", "출력 이름"));
                        ui.add(
                            TextEdit::singleline(&mut m.alias)
                                .hint_text(hint)
                                .desired_width(ui.available_width() - 85.),
                        );
                        if ui
                            .small_button("+")
                            .on_hover_text(Command::Add.title())
                            .clicked()
                        {
                            add = Some(m.clone())
                        }
                        if ui.small_button("×").clicked() {
                            remove = Some(i)
                        }
                    });
                });
            }
            if let Some(m) = add {
                metrics.push(m)
            }
            if let Some(i) = remove {
                metrics.remove(i);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn restart_auto_apply_manual_switch_undo_and_key_exclusion() {
        let d = tempfile::tempdir().unwrap();
        let config = || Languages::load(Some(d.path().to_owned()));
        let a = d.path().join("a.csv");
        let b = d.path().join("b.txt");
        fs::write(&a, "store,amount,date\nA,12,01\n").unwrap();
        fs::write(&b, "date\tamount\tstore\n02\t8\tA\n").unwrap();
        {
            let mut app = Desktop::new(&Context::default(), config());
            app.open(a);
            let tab = &mut app.tabs[app.active];
            tab.plan.keys.push(0);
            tab.set_metrics(0, vec![Metric::new(0, Op::Sum)]);
            assert!(tab.plan.metrics.is_empty());
            tab.set_metrics(1, vec![Metric::new(1, Op::Sum), Metric::new(1, Op::Mean)]);
            let src = tab.source.as_ref().unwrap();
            let mut invalid = tab.plan.clone();
            invalid.keys.push(1);
            assert!(src.run(&invalid, &Progress::default()).is_err());
            app.patterns
                .register(Some(d.path()), Pattern::new("auto", true, src, &tab.plan))
                .unwrap();
            tab.plan.keys = vec![2];
            app.patterns
                .register(
                    Some(d.path()),
                    Pattern::new("manual", false, src, &tab.plan),
                )
                .unwrap();
        }
        let mut app = Desktop::new(&Context::default(), config());
        app.open(b);
        let i = app.active;
        assert_eq!(app.tabs[i].plan.keys, [2]);
        assert_eq!(app.tabs[i].plan.output, Format::Csv);
        assert_eq!(app.tabs[i].plan.metrics.len(), 2);
        app.pattern_action(Action::Apply(0));
        assert_eq!(app.tabs[i].plan.keys, [0]);
        app.dispatch(Command::Undo);
        assert_eq!(app.tabs[i].plan.keys, [2]);
        app.dispatch(Command::AllKeys);
        assert_eq!(app.tabs[i].plan.keys, [0, 2]);
        app.tabs[i].set_metrics(1, vec![]);
        app.dispatch(Command::AllKeys);
        assert_eq!(app.tabs[i].plan.keys, [0, 1, 2]);
    }
}
