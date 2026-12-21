//! Menu, palette and toolbar share a command catalog and availability checks.
//! Adapted from seere's MIT-licensed desktop controls.
use super::*;
use Command::*;

macro_rules! commands {
    ($($id:ident => ($icon:literal,$ja:literal,$en:literal,$zh:literal,$ko:literal)),+ $(,)?)=>{
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        pub(super) enum Command { $($id),+ }
        impl Command {
            fn glyph(self)-> &'static str {match self {$(Self::$id => $icon),+}}
            fn labels(self)-> [&'static str;4] {match self {$(Self::$id => [$ja,$en,$zh,$ko]),+}}
            pub(super) fn title(self)-> &'static str {match self {$(Self::$id => tr!($ja,$en,$zh,$ko)),+}}
        }
    }
}
commands! {
    Folder=>("folder-plus","フォルダを追加","Add folder","添加文件夹","폴더 추가"),
    Folders=>("panel-left","フォルダビュー","Folders","文件夹视图","폴더 보기"),
    Reveal=>("folder-open","現在地を表示","Reveal active file","显示当前文件","현재 파일 표시"),
    Open=>("folder-open","ファイルを開く","Open files","打开文件","파일 열기"),
    OpenAny=>("file-text","すべてのファイルから選択","Open from all files","从所有文件中选择","모든 파일에서 선택"),
    Sample=>("file-text","サンプルで試す","Try sample data","试用示例数据","예제 데이터 사용"),
    Reload=>("refresh-cw","再読込","Reload","重新加载","다시 열기"),
    Save=>("save","新規ファイルに保存","Save new file","另存为新文件","새 파일로 저장"),
    Close=>("x","タブを閉じる","Close tab","关闭标签页","탭 닫기"),
    Undo=>("undo","集計設定を元に戻す","Undo settings change","撤销汇总设置","집계 설정 실행 취소"),
    Redo=>("redo","集計設定をやり直す","Redo settings change","重做汇总设置","집계 설정 다시 실행"),
    Duplicate=>("duplicate","タブを複製","Duplicate tab","复制标签页","탭 복제"),
    Find=>("search","列を検索","Find column","搜索列","열 찾기"),
    ClearFind=>("x","列の検索を解除","Clear column search","清除列搜索","열 검색 지우기"),
    Columns=>("list","列設定","Columns","列设置","열 설정"),
    Register=>("bookmark","パターンを登録","Register pattern","注册模式","패턴 등록"),
    PatternsList=>("bookmark","登録パターン","Saved patterns","已保存的模式","저장된 패턴"),
    Input=>("table-2","元データ","Source","源数据","원본 데이터"),
    Split=>("split","分割","Split","拆分","분할"),
    Output=>("summary","集計結果","Summary","汇总结果","집계 결과"),
    Palette=>("square-terminal","コマンドパレット","Command palette","命令面板","명령 팔레트"),
    Settings=>("settings","設定","Settings","设置","설정"),
    Add=>("plus","集計方法を追加","Add metric","添加统计项","집계 방식 추가"),
    AllKeys=>("key","全列をキーに指定","Select all keys","选择所有分组列","모든 키 선택"),
    ClearKeys=>("x","グループキーを解除","Clear group keys","清除分组列","그룹 키 지우기"),
    Run=>("sigma","集計する","Aggregate","开始汇总","집계 실행"),
    Stop=>("stop","集計を中止","Cancel aggregation","取消汇总","집계 취소"),
    Previous=>("arrow-left","前のタブ","Previous tab","上一个标签页","이전 탭"),
    Next=>("arrow-right","次のタブ","Next tab","下一个标签页","다음 탭"),
    About=>("info","nanshe について","About nanshe","关于 nanshe","nanshe 정보"),
}
const GROUPS: [&[Command]; 6] = [
    &[Open, OpenAny, Folder, Sample, Reload, Save, Close],
    &[Undo, Redo, Duplicate],
    &[Find, ClearFind],
    &[
        Folders, Reveal, Columns, Input, Split, Output, Palette, Settings, About,
    ],
    &[Add, AllKeys, ClearKeys, Register, PatternsList, Run, Stop],
    &[Previous, Next, Duplicate, Close],
];
fn heads() -> [&'static str; 6] {
    [
        tr!("ファイル", "File", "文件", "파일"),
        tr!("編集", "Edit", "编辑", "편집"),
        tr!("検索", "Search", "搜索", "검색"),
        tr!("表示", "View", "视图", "보기"),
        tr!("データ", "Data", "数据", "데이터"),
        tr!("ウィンドウ", "Window", "窗口", "창"),
    ]
}

impl Command {
    fn key(self) -> Option<(Key, bool)> {
        Some(match self {
            Open => (Key::O, false),
            Save => (Key::S, false),
            Close => (Key::W, false),
            Reload => (Key::R, false),
            Undo => (Key::Z, false),
            Redo => (Key::Z, true),
            Duplicate => (Key::D, true),
            Find => (Key::F, false),
            Folders => (Key::B, false),
            Columns => (Key::B, true),
            Folder => (Key::O, true),
            Palette => (Key::P, true),
            Settings => (Key::Comma, false),
            Run => (Key::Enter, false),
            Previous => (Key::Tab, true),
            Next => (Key::Tab, false),
            _ => return None,
        })
    }
    fn keys(self) -> String {
        self.key().map_or_else(String::new, |(key, shift)| {
            format!(
                "{}+{}{}",
                if cfg!(target_os = "macos") {
                    "Cmd"
                } else {
                    "Ctrl"
                },
                if shift { "Shift+" } else { "" },
                if key == Key::Comma { "," } else { key.name() }
            )
        })
    }
    fn hint(self) -> String {
        let key = self.keys();
        if key.is_empty() {
            self.title().into()
        } else {
            format!("{}   {key}", self.title())
        }
    }
}

#[derive(Default)]
pub(super) struct Chrome {
    group: Option<usize>,
    cursor: Option<usize>,
    query: String,
    palette: bool,
    dialog: Option<Command>,
    composing: bool,
    scroll_cursor: bool,
    pub(super) reveal_tab: bool,
    pub(super) folders_hidden: bool,
    pub(super) tree: folders::Sidebar,
    pub(super) folder_width: Option<f32>,
    saved_width: Option<f32>,
}
fn step(cursor: Option<usize>, count: usize, key: Key) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match key {
        Key::Home => 0,
        Key::End => count - 1,
        Key::ArrowDown => cursor.map_or(0, |i| (i + 1) % count),
        _ => cursor.map_or(count - 1, |i| (i + count - 1) % count),
    })
}
impl Chrome {
    pub(super) fn new(width: Option<f32>) -> Self {
        Self {
            folder_width: width,
            saved_width: width,
            ..Default::default()
        }
    }
    fn menu(&mut self, group: Option<usize>) {
        self.group = group;
        self.cursor = None;
    }
    fn filtered(&self) -> Vec<Command> {
        let query = self.query.trim().to_lowercase();
        GROUPS
            .iter()
            .flat_map(|g| g.iter().copied())
            .filter(|&c| {
                c != Palette
                    && (c
                        .labels()
                        .iter()
                        .any(|name| name.to_lowercase().contains(&query))
                        || c.keys().to_lowercase().contains(&query))
            })
            .fold(Vec::new(), |mut v, c| {
                if !v.contains(&c) {
                    v.push(c);
                }
                v
            })
    }
    fn keyboard(&mut self, ctx: &Context, blocked: bool) -> Option<Command> {
        if blocked || !ctx.input(|i| i.focused) {
            self.menu(None);
            self.composing = false;
            return None;
        }
        let editing = ctx.wants_keyboard_input();
        let mut ime = self.composing;
        ctx.input(|i| {
            for e in &i.events {
                if let Event::Ime(ev) = e {
                    self.composing = matches!(ev,egui::ImeEvent::Preedit(t) if !t.is_empty());
                    ime |= matches!(ev, egui::ImeEvent::Preedit(_) | egui::ImeEvent::Commit(_));
                }
            }
        });
        if ime {
            return None;
        }
        let mut cmd = None;
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                let Event::Key {
                    key,
                    pressed: true,
                    modifiers: m,
                    repeat,
                    ..
                } = e
                else {
                    return self.group.is_none()
                        || !matches!(
                            e,
                            Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_)
                        );
                };
                if *key == Key::F10 && m.is_none() && !self.palette {
                    if !repeat {
                        self.menu(if self.group.is_some() { None } else { Some(0) });
                    }
                    return false;
                }
                if self.palette || self.group.is_some() {
                    let group = self.group;
                    let items = if let Some(g) = group {
                        GROUPS[g].to_vec()
                    } else {
                        self.filtered()
                    };
                    match key {
                        Key::Escape => {
                            self.menu(None);
                            self.palette = false;
                        }
                        Key::ArrowLeft | Key::ArrowRight if group.is_some() => self.menu(Some(
                            (group.unwrap() + if *key == Key::ArrowRight { 1 } else { 5 }) % 6,
                        )),
                        Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End
                            if group.is_some() || matches!(key, Key::ArrowDown | Key::ArrowUp) =>
                        {
                            self.cursor = step(self.cursor, items.len(), *key);
                            self.scroll_cursor = true;
                        }
                        Key::Enter | Key::Space if *key == Key::Enter || group.is_some() => {
                            if !repeat {
                                cmd = self.cursor.or(Some(0)).and_then(|n| items.get(n).copied());
                            }
                        }
                        _ => return self.palette,
                    }
                    return false;
                }
                if m.command
                    && !m.alt
                    && !(editing && *key == Key::Z)
                    && let Some(c) = GROUPS
                        .iter()
                        .flat_map(|g| g.iter().copied())
                        .find(|c| c.key() == Some((*key, m.shift)))
                {
                    if !repeat {
                        cmd = Some(c);
                    }
                    return false;
                }
                true
            })
        });
        cmd
    }
}
fn rule(ui: &Ui) -> Stroke {
    Stroke::new(1_f32, colors(ui).line)
}
fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(17., 18.), Sense::hover());
    ui.painter()
        .vline(rect.center().x, rect.y_range(), rule(ui));
}
fn row(ui: &mut Ui, h: f32, bg: Color32, draw: impl FnOnce(&mut Ui)) {
    let rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), h));
    ui.painter().rect_filled(rect, 0., bg);
    ui.painter()
        .hline(rect.x_range(), rect.bottom() - 0.5, rule(ui));
    ui.allocate_ui_with_layout(rect.size(), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        ui.add_space(9.);
        draw(ui);
    });
}

fn tool(ui: &mut Ui, c: Command, enabled: bool, selected: bool, label: &str) -> bool {
    let font = FontId::proportional(12.);
    let text_width = ui
        .painter()
        .layout_no_wrap(label.into(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let width = if label.is_empty() {
        33.
    } else {
        37. + text_width
    };
    let (rect, r) = ui.allocate_exact_size(
        vec2(width, 32.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let active = selected && matches!(c, Columns | Input | Split | Output | Run | Save);
    let mut color = if active {
        Color32::WHITE
    } else if selected || matches!(c, Run | Save) {
        colors(ui).accent
    } else {
        ui.visuals().text_color()
    };
    if active {
        ui.painter().rect_filled(rect.shrink(2.), 6., RUST);
    } else if selected || enabled && (r.hovered() || r.has_focus()) {
        ui.painter()
            .rect_filled(rect.shrink(1.), 6., ui.visuals().selection.bg_fill);
    }
    if !enabled {
        color = color.linear_multiply(0.38);
    }
    let size = if label.is_empty() { 18. } else { 15. };
    let center = pos2(rect.left() + 16.5, rect.center().y);
    icons::paint(
        ui,
        Rect::from_center_size(center, vec2(size, size)),
        c.glyph(),
        color,
    );
    if !label.is_empty() {
        ui.painter().text(
            pos2(rect.left() + 28., center.y),
            Align2::LEFT_CENTER,
            label,
            font,
            color,
        );
    }
    let r = if enabled {
        r.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        r
    };
    let mut hint = c.hint();
    if !enabled && matches!(c, Save | Split | Output) {
        hint.push_str(tr!(
            "\n先に集計を実行してください",
            "\nAggregate the table first",
            "\n请先汇总数据",
            "\n먼저 집계를 실행하세요"
        ));
    }
    r.on_hover_text(hint).clicked() && enabled
}

impl Desktop {
    fn enabled(&self, c: Command) -> bool {
        let tab = self.tabs.get(self.active);
        let free = tab.filter(|t| t.job.is_none());
        let valid = free.filter(|t| t.source.is_some());
        match c {
            Open | OpenAny | Folder | Folders | Sample | Settings | Palette | About => true,
            Close | Reload => free.is_some(),
            Register | Run => valid.is_some_and(|t| !t.plan.is_empty()),
            PatternsList => true,
            Add => valid.is_some_and(|t| {
                t.plan.keys.len() < t.source.as_ref().unwrap().preview.headers.len()
            }),
            Find | Duplicate | AllKeys => valid.is_some(),
            Save => valid.is_some_and(|t| t.report.is_some()),
            Columns => tab.is_some(),
            Reveal => tab.is_some_and(|t| t.sample.is_none()),
            Input => tab.is_some_and(|t| t.source.is_some()),
            Output | Split => tab.is_some_and(|t| t.report.is_some()),
            ClearKeys => valid.is_some_and(|t| !t.plan.keys.is_empty()),
            ClearFind => valid.is_some_and(|t| t.search.is_some()),
            Previous | Next => self.tabs.len() > 1,
            Stop => tab.is_some_and(|t| t.job.as_ref().is_some_and(|j| !j.saving)),
            Undo => valid.is_some_and(|t| !t.undo.is_empty()),
            Redo => valid.is_some_and(|t| !t.redo.is_empty()),
        }
    }
    fn checked(&self, c: Command) -> bool {
        if c == Folders {
            return !self.chrome.folders_hidden;
        }
        let Some(t) = self.tabs.get(self.active) else {
            return false;
        };
        match c {
            Columns | Input | Split | Output => t.view == c,
            Find => t.search.is_some() && t.view == Columns,
            _ => false,
        }
    }
    pub(super) fn dispatch(&mut self, c: Command) {
        if !self.enabled(c) {
            return;
        }
        self.chrome.menu(None);
        self.chrome.palette = false;
        match c {
            Open | OpenAny => self.browse(c == OpenAny),
            Folder => {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    self.open(path)
                }
            }
            Folders => self.chrome.folders_hidden = !self.chrome.folders_hidden,
            Reveal => {
                self.chrome.folders_hidden = false;
                self.chrome.tree.reveal_active(&self.tabs[self.active].path)
            }
            Sample => self.sample(),
            Close => self.close(self.active),
            Previous => self.active = (self.active + self.tabs.len() - 1) % self.tabs.len(),
            Next => self.active = (self.active + 1) % self.tabs.len(),
            Duplicate => {
                let mut copy = self.tabs[self.active].duplicate();
                copy.copy_number = self
                    .tabs
                    .iter()
                    .filter(|t| t.path == copy.path)
                    .map(|t| t.copy_number)
                    .max()
                    .unwrap_or(1)
                    + 1;
                self.active += 1;
                self.tabs.insert(self.active, copy);
            }
            PatternsList => self.editor = Some(Editor::List),
            Register => self.editor = Some(Editor::register(&self.tabs[self.active])),
            Palette => {
                self.chrome.palette = true;
                self.chrome.query.clear();
                self.chrome.cursor = Some(0);
                self.chrome.scroll_cursor = true
            }
            Settings | About => self.chrome.dialog = Some(c),
            _ => {
                let t = &mut self.tabs[self.active];
                match c {
                    Save | Run => t.start(c == Save),
                    Reload => t.reload(&self.patterns),
                    Stop => {
                        if let Some(j) = &t.job {
                            j.progress.cancel.store(true, Ordering::Relaxed)
                        }
                    }
                    Columns | Input | Split | Output => t.view = c,
                    Find => {
                        t.view = Columns;
                        t.search.get_or_insert_default();
                        t.focus_search = true
                    }
                    ClearFind => t.search = None,
                    Undo | Redo => {
                        t.view = Columns;
                        t.history(c == Redo)
                    }
                    Add => {
                        t.view = Columns;
                        let col = (0..t.source.as_ref().unwrap().preview.headers.len())
                            .find(|i| !t.plan.keys.contains(i))
                            .unwrap();
                        self.editor = Some(Editor::methods(t, col));
                    }
                    AllKeys | ClearKeys => {
                        t.view = Columns;
                        let before = t.plan.clone();
                        match c {
                            AllKeys => {
                                t.plan.keys = (0..t.source.as_ref().unwrap().preview.headers.len())
                                    .filter(|&i| !t.plan.has_metric(i))
                                    .collect()
                            }
                            _ => t.plan.keys.clear(),
                        }
                        t.changed(before)
                    }
                    _ => unreachable!(),
                }
            }
        }
        if matches!(c, Next | Previous | Duplicate | Close | Open | Sample) {
            self.chrome.reveal_tab = true
        }
    }
    fn items(&self, ui: &mut Ui, items: &[Command], cmd: &mut Option<Command>) {
        ui.spacing_mut().item_spacing.y = 1.;
        for (i, &c) in items.iter().enumerate() {
            let enabled = self.enabled(c);
            let selected = self.chrome.cursor == Some(i);
            let (rect, r) = ui.allocate_exact_size(
                vec2(ui.available_width(), 32.),
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            let mut color = ui.visuals().text_color();
            if selected || r.hovered() && enabled {
                ui.painter()
                    .rect_filled(rect, 5., ui.visuals().selection.bg_fill);
            }
            if selected && self.chrome.scroll_cursor {
                r.scroll_to_me(None);
            }
            if !enabled {
                color = color.linear_multiply(0.42);
            }
            let y = rect.center().y;
            if self.checked(c) {
                icons::paint(
                    ui,
                    Rect::from_center_size(pos2(rect.left() + 6., y), vec2(10., 10.)),
                    "check",
                    colors(ui).accent,
                );
            }
            icons::paint(
                ui,
                Rect::from_center_size(pos2(rect.left() + 18., y), vec2(16., 16.)),
                c.glyph(),
                if self.checked(c) {
                    colors(ui).accent
                } else {
                    color
                },
            );
            ui.painter().text(
                pos2(rect.left() + 36., y),
                Align2::LEFT_CENTER,
                c.title(),
                FontId::proportional(13.),
                color,
            );
            ui.painter().text(
                pos2(rect.right() - 10., y),
                Align2::RIGHT_CENTER,
                c.keys(),
                FontId::proportional(12.),
                color,
            );
            if enabled && r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                *cmd = Some(c)
            }
        }
    }

    pub(super) fn header(&mut self, ctx: &Context) {
        let blocked = self.editor.is_some()
            || self.chrome.dialog.is_some()
            || ctx.memory(|m| m.any_popup_open());
        let mut cmd = self.chrome.keyboard(ctx, blocked);
        let mut anchor = Pos2::ZERO;
        TopBottomPanel::top("header")
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                let width = ui.available_width();
                row(ui, 43., colors(ui).surface, |ui| {
                    ui.image((self.icon.id(), vec2(27., 27.)));
                    ui.add_space(7.);
                    ui.label(
                        RichText::new("nanshe")
                            .size(19.)
                            .strong()
                            .color(colors(ui).accent),
                    );
                    ui.add_space(16.);
                    for (g, title) in heads().iter().enumerate() {
                        let font = FontId::proportional(14.);
                        let w = ui
                            .painter()
                            .layout_no_wrap(title.to_string(), font.clone(), colors(ui).ink)
                            .size()
                            .x
                            + 24.;
                        let (rect, r) = ui.allocate_exact_size(vec2(w, 32.), Sense::click());
                        if r.clicked() {
                            self.chrome
                                .menu((self.chrome.group != Some(g)).then_some(g))
                        } else if self.chrome.group.is_some()
                            && self.chrome.group != Some(g)
                            && r.hovered()
                            && ui.input(|i| i.pointer.delta() != Vec2::ZERO)
                        {
                            self.chrome.menu(Some(g))
                        }
                        let open = self.chrome.group == Some(g);
                        if open {
                            anchor = rect.left_bottom() + vec2(0., 4.)
                        }
                        if open || r.hovered() || r.has_focus() {
                            ui.painter().rect_filled(
                                rect.shrink(1.),
                                5.,
                                ui.visuals().selection.bg_fill,
                            );
                        }
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            title,
                            font,
                            colors(ui).ink,
                        );
                        r.on_hover_cursor(CursorIcon::PointingHand);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(9.);
                        for c in [Settings, Palette] {
                            if tool(ui, c, true, false, "") {
                                cmd = Some(c)
                            }
                        }
                    });
                });
                row(ui, 42., colors(ui).paper, |ui| {
                    let mut button = |ui: &mut Ui, c: Command, label: &str| {
                        let selected = match c {
                            Run => self.enabled(Run) && !self.enabled(Save),
                            Save => self.enabled(Save),
                            _ => self.checked(c),
                        };
                        if tool(ui, c, self.enabled(c), selected, label) {
                            cmd = Some(c)
                        }
                    };
                    for group in [
                        &[Open, Folder, Reload][..],
                        &[Undo, Redo, Duplicate],
                        &[Find, Add],
                    ] {
                        for &c in group {
                            button(ui, c, "")
                        }
                        divider(ui);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(10.);
                        button(
                            ui,
                            Save,
                            if width > 910. {
                                Save.title()
                            } else {
                                tr!("保存", "Save", "保存", "저장")
                            },
                        );
                        ui.add_space(4.);
                        if self.enabled(Stop) {
                            button(ui, Stop, Stop.title())
                        } else {
                            button(ui, Run, Run.title())
                        }
                        divider(ui);
                        for c in [Output, Split, Input, Columns] {
                            button(
                                ui,
                                c,
                                if width > 1020. || c == Columns {
                                    c.title()
                                } else {
                                    ""
                                },
                            );
                        }
                        if width > 1250. {
                            ui.add_space(10.);
                            ui.label(
                                RichText::new(tr!(
                                    "元ファイルは読み取り専用",
                                    "Source is read-only",
                                    "源文件只读",
                                    "원본은 읽기 전용"
                                ))
                                .size(12.)
                                .color(colors(ui).muted),
                            );
                        }
                    });
                });
            });
        if !self.chrome.folders_hidden {
            let active = self
                .tabs
                .get(self.active)
                .filter(|t| t.sample.is_none())
                .map(|t| t.path.as_path());
            let reserve = if self.tabs.is_empty() { 320. } else { 620. };
            let mut action = None;
            let file = self.chrome.folder_panel(ctx, reserve, active, |ui| {
                action = columns::pattern_list(ui, &self.patterns, self.tabs.get(self.active));
            });
            if let Some(path) = file {
                self.open_from_folder(path);
            }
            if let Some(action) = action {
                self.pattern_action(action);
            }
            if let Some(w) = self.chrome.folder_width
                && self.chrome.saved_width != Some(w)
                && !ctx.input(|i| i.pointer.primary_down())
            {
                self.languages.save_width(w);
                self.chrome.saved_width = Some(w);
            }
        }
        self.tab_bar(ctx, &mut cmd);
        if let Some(g) = self.chrome.group {
            let response = Area::new(Id::new(("menu", g)))
                .order(Order::Foreground)
                .movable(false)
                .fixed_pos(anchor)
                .show(ctx, |ui| {
                    Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width(346.);
                        self.items(ui, GROUPS[g], &mut cmd);
                    });
                });
            if response.response.clicked_elsewhere()
                && ctx.input(|i| i.pointer.interact_pos().is_none_or(|p| p.y > 43.))
            {
                self.chrome.menu(None)
            }
        }
        if self.chrome.palette {
            let modal = Modal::new(Id::new("palette")).show(ctx, |ui| {
                ui.set_width(470.);
                let r = ui.add(
                    TextEdit::singleline(&mut self.chrome.query)
                        .return_key(None)
                        .desired_width(f32::INFINITY)
                        .hint_text(Palette.title()),
                );
                r.request_focus();
                if r.changed() {
                    self.chrome.cursor = Some(0);
                    self.chrome.scroll_cursor = true
                }
                let items = self.chrome.filtered();
                ScrollArea::vertical().max_height(365.).show(ui, |ui| {
                    if items.is_empty() {
                        ui.weak(tr!(
                            "該当する操作がありません",
                            "No matching commands",
                            "没有匹配的命令",
                            "일치하는 명령 없음"
                        ));
                    }
                    self.items(ui, &items, &mut cmd);
                });
            });
            if modal.should_close() {
                self.chrome.palette = false
            }
        }
        if let Some(dialog) = self.chrome.dialog {
            let mut close = false;
            let modal = Modal::new(Id::new("preferences")).show(ctx, |ui| {
                ui.set_width(405.);
                ui.horizontal(|ui| {
                    ui.image((self.icon.id(), vec2(35., 35.)));
                    ui.heading(dialog.title());
                });
                ui.separator();
                if dialog == Settings {
                    ui.horizontal(|ui| {
                        ui.label(tr!("表示言語", "Language", "显示语言", "표시 언어"));
                        self.languages.menu(ui);
                        if self.languages.apply(true) {
                            setup_fonts(ctx)
                        }
                    });
                    self.languages.notice(ui);
                    ui.horizontal(|ui| {
                        ui.label(tr!("外観", "Appearance", "外观", "화면 모드"));
                        for (theme, label) in [
                            (Theme::Light, tr!("ライト", "Light", "浅色", "라이트")),
                            (Theme::Dark, tr!("ダーク", "Dark", "深色", "다크")),
                        ] {
                            if ui.selectable_label(ctx.theme() == theme, label).clicked() {
                                ctx.set_theme(theme);
                                self.languages.save_dark(theme == Theme::Dark)
                            }
                        }
                    });
                    ui.separator();
                    ui.label(format!(
                        "F10    {}     ·     {}",
                        tr!("メニュー", "Menus", "菜单", "메뉴"),
                        Palette.hint()
                    ));
                    if ui.button(About.title()).clicked() {
                        self.chrome.dialog = Some(About)
                    }
                } else {
                    ui.strong(concat!("nanshe  ", env!("CARGO_PKG_VERSION")));
                    ui.label(tr!(
                        "CSV・TSV を端末内で集計し、新規ファイルに保存します。",
                        "Summarize CSV and TSV files locally and save a new file.",
                        "在本地汇总 CSV 和 TSV，保存为新文件。",
                        "CSV와 TSV를 기기에서 집계하고 새 파일로 저장합니다."
                    ));
                    ui.weak("© 2026 nanshe contributors · MIT");
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    close = ui.button(tr!("閉じる", "Close", "关闭", "닫기")).clicked()
                });
            });
            if close || modal.should_close() {
                self.chrome.dialog = None
            }
        }
        self.chrome.scroll_cursor = false;
        if let Some(c) = cmd {
            self.dispatch(c)
        }
    }

    fn tab_bar(&mut self, ctx: &Context, cmd: &mut Option<Command>) {
        let mut close = None;
        TopBottomPanel::top("tabs")
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                row(ui, 42., colors(ui).strip, |ui| {
                    if tool(ui, Folders, true, self.checked(Folders), "") {
                        *cmd = Some(Folders)
                    }
                    let available = ui.available_width();
                    ScrollArea::horizontal()
                        .id_salt("files")
                        .max_width(available - 48.)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (i, tab) in self.tabs.iter().enumerate() {
                                    let active = i == self.active;
                                    let name = tab.name();
                                    let font = FontId::proportional(13.);
                                    let color = if active {
                                        colors(ui).accent
                                    } else {
                                        colors(ui).muted
                                    };
                                    let p = ui.painter();
                                    let label = p.layout_no_wrap(name.clone(), font, color);
                                    let (rect, _) = ui.allocate_exact_size(
                                        vec2(label.size().x.min(164.) + 63., 36.),
                                        Sense::hover(),
                                    );
                                    let x = Rect::from_center_size(
                                        rect.right_center() - vec2(14., 0.),
                                        vec2(22., 22.),
                                    );
                                    let hit = ui.interact(
                                        rect.with_max_x(x.left()),
                                        ui.id().with(("tab", i)),
                                        Sense::click(),
                                    );
                                    if active {
                                        ui.painter().rect_filled(rect, 5., colors(ui).paper);
                                        ui.painter().hline(
                                            rect.x_range(),
                                            rect.top() + 1.,
                                            Stroke::new(2_f32, color),
                                        );
                                        if self.chrome.reveal_tab {
                                            hit.scroll_to_me(None)
                                        }
                                    } else if hit.hovered() {
                                        ui.painter().rect_filled(
                                            rect,
                                            5.,
                                            ui.visuals().selection.bg_fill,
                                        );
                                    }
                                    icons::paint(
                                        ui,
                                        Rect::from_center_size(
                                            rect.left_center() + vec2(16., 0.),
                                            vec2(15., 15.),
                                        ),
                                        "table-2",
                                        color,
                                    );
                                    ui.painter()
                                        .with_clip_rect(rect.with_max_x(x.left() - 3.))
                                        .galley(
                                            rect.left_center() + vec2(29., -label.size().y / 2.),
                                            label,
                                            color,
                                        );
                                    if hit.clicked() {
                                        self.active = i
                                    }
                                    if hit.middle_clicked() {
                                        close = Some(i)
                                    }
                                    hit.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(
                                        if tab.sample.is_some() {
                                            name
                                        } else {
                                            tab.path.display().to_string()
                                        },
                                    );
                                    if tab.job.is_some() {
                                        ui.put(x, Spinner::new().size(14.));
                                    } else {
                                        let hit = ui.interact(
                                            x,
                                            ui.id().with(("close", i)),
                                            Sense::click(),
                                        );
                                        if hit.hovered() || hit.has_focus() {
                                            ui.painter().rect_filled(x, 4., colors(ui).line);
                                        }
                                        icons::paint(ui, x.shrink(3.), "x", color);
                                        if hit.on_hover_text(Close.title()).clicked() {
                                            close = Some(i)
                                        }
                                    }
                                }
                                let (rect, r) =
                                    ui.allocate_exact_size(vec2(32., 32.), Sense::click());
                                if r.hovered() {
                                    ui.painter().rect_filled(
                                        rect,
                                        5.,
                                        ui.visuals().selection.bg_fill,
                                    );
                                }
                                icons::paint(ui, rect.shrink(7.), "plus", colors(ui).ink);
                                if r.on_hover_text(Open.hint()).clicked() {
                                    *cmd = Some(Open)
                                }
                            });
                        });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(9.);
                        if tool(ui, Close, self.enabled(Close), false, "") {
                            *cmd = Some(Close)
                        }
                    });
                });
            });
        self.chrome.reveal_tab = false;
        if let Some(i) = close {
            self.close(i)
        }
    }
}
impl Chrome {
    fn folder_panel(
        &mut self,
        ctx: &Context,
        reserve: f32,
        active: Option<&std::path::Path>,
        bottom: impl FnOnce(&mut Ui),
    ) -> Option<PathBuf> {
        const MIN_FOLDER_WIDTH: f32 = 168.;
        const MAX_FOLDER_WIDTH: f32 = 416.;
        let id = Id::new("folders");
        let available = ctx.available_rect();
        let max_width = (available.width() - reserve).clamp(MIN_FOLDER_WIDTH, MAX_FOLDER_WIDTH);
        let divider = id.with("divider");
        // Read this frame's drag before laying out either pane. A temporary
        // reduction in window size must not overwrite the user's chosen width.
        if let Some(r) = ctx.read_response(divider)
            && (r.dragged_by(egui::PointerButton::Primary)
                || r.drag_stopped_by(egui::PointerButton::Primary))
            && let Some(pos) = r.interact_pointer_pos()
        {
            self.folder_width = Some((pos.x - available.left()).clamp(MIN_FOLDER_WIDTH, max_width));
        }
        let width = self
            .folder_width
            .unwrap_or((available.width() * 0.32).min(232.))
            .clamp(MIN_FOLDER_WIDTH, max_width);
        egui::SidePanel::left(id)
            .frame(egui::Frame::NONE)
            .resizable(false)
            .exact_width(width)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                ui.painter().rect_filled(rect, 0., colors(ui).surface);
                bottom(ui);
                let file = self.tree.show(ui, active);
                let x = rect.right();
                let radius = ui.style().interaction.resize_grab_radius_side;
                let grab = Rect::from_x_y_ranges(x - radius..=x + radius, rect.y_range());
                ui.set_clip_rect(available);
                let handle = ui
                    .interact(grab, divider, Sense::click_and_drag())
                    .on_hover_and_drag_cursor(egui::CursorIcon::ResizeHorizontal);
                let stroke = if handle.hovered() || handle.dragged() {
                    Stroke::new(2_f32, colors(ui).accent)
                } else {
                    rule(ui)
                };
                ui.painter()
                    .vline(x - stroke.width / 2., rect.y_range(), stroke);
                file
            })
            .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }
    fn input(c: &mut Chrome, events: Vec<Event>, blocked: bool) -> (Option<Command>, Vec<Event>) {
        let ctx = Context::default();
        let mut result = None;
        let _ = ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                result = Some((c.keyboard(ctx, blocked), ctx.input(|i| i.events.clone())));
            },
        );
        result.unwrap()
    }
    #[test]
    fn folder_divider_tracks_drag_and_restores_width_after_window_shrinks() {
        let ctx = Context::default();
        let mut chrome = Chrome::default();
        let mut frame = |width, x, press: Option<bool>| {
            let pos = pos2(x, 130.);
            let mut events = vec![Event::PointerMoved(pos)];
            if let Some(pressed) = press {
                events.push(Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 480.))),
                events,
                ..Default::default()
            };
            let mut edge = 0.;
            let out = ctx.run(input, |ctx| {
                assert_eq!(chrome.folder_panel(ctx, 320., None, |_| {}), None);
                edge = ctx.available_rect().left();
            });
            (edge, out.platform_output.cursor_icon)
        };
        assert_eq!(frame(1000., 231., None).0, 232.);
        assert_eq!(
            frame(1000., 231., None).1,
            egui::CursorIcon::ResizeHorizontal
        );
        frame(1000., 231., Some(true));
        assert_eq!(frame(1000., 900., None).0, 416.);
        assert_eq!(frame(1000., 350., Some(false)).0, 350.);
        assert_eq!(frame(500., 100., None).0, 180.);
        assert_eq!(frame(1000., 100., None).0, 350.);
        frame(1000., 351., Some(true));
        assert_eq!(frame(1000., 80., None).0, 168.);
        assert_eq!(frame(1000., 80., Some(false)).0, 168.);
    }

    #[test]
    fn navigation_consumes_keys_before_grid_and_only_in_its_window() {
        let mut main = Chrome::default();
        let mut detached = Chrome::default();
        let press = |k| key(k, Modifiers::NONE);
        let (cmd, events) = input(
            &mut detached,
            vec![
                press(Key::F10),
                press(Key::ArrowLeft),
                press(Key::ArrowDown),
                press(Key::Enter),
            ],
            false,
        );
        assert_eq!(cmd, Some(Previous));
        assert!(events.is_empty());
        assert_eq!(detached.group, Some(5));
        assert_eq!(
            input(&mut main, vec![press(Key::ArrowRight)], false)
                .1
                .len(),
            1
        );
        assert_eq!(main.group, None);
        assert!(
            input(
                &mut detached,
                vec![
                    press(Key::ArrowRight),
                    press(Key::ArrowUp),
                    press(Key::Escape)
                ],
                false
            )
            .1
            .is_empty()
        );
        assert_eq!(detached.group, None);
    }

    #[test]
    fn shortcuts_and_multilingual_palette() {
        let mut chrome = Chrome::default();
        for c in GROUPS.iter().flat_map(|g| g.iter().copied()) {
            if let Some((k, shift)) = c.key() {
                let m = Modifiers {
                    shift,
                    ..Modifiers::COMMAND
                };
                assert_eq!(input(&mut chrome, vec![key(k, m)], false).0, Some(c));
                assert_eq!(input(&mut chrome, vec![key(k, m)], true).0, None);
            }
        }
        for label in Folder.labels() {
            chrome.query = label.into();
            assert_eq!(chrome.filtered(), vec![Folder]);
        }
    }
    #[test]
    fn width_and_theme_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        let settings = || Languages::load(Some(dir.path().into()));
        settings().save_width(301.);
        settings().save_dark(true);
        assert_eq!(settings().width(), Some(301.));
        assert!(settings().dark());
        std::fs::write(dir.path().join("folder-width"), "NaN").unwrap();
        assert_eq!(settings().width(), None);
    }
    #[test]
    fn folder_rejections_keep_the_active_table_and_all_files_accepts_other_names() {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| dir.path().join(name);
        for name in ["orders.TxT", "orders", "orders.dat"] {
            std::fs::write(path(name), "item\tunits\nx\t2\n").unwrap();
        }
        std::fs::write(path("bad.txt"), b"\0a,b").unwrap();
        let ctx = Context::default();
        let mut app = Desktop::new(&ctx, Languages::load(None));
        app.tabs.clear();
        app.active = 0;
        app.open_from_folder(path("orders.TxT"));
        app.dispatch(AllKeys);
        assert_eq!(app.tabs[0].plan.output, Format::Tsv);
        for name in ["orders.dat", "bad.txt"] {
            app.open_from_folder(path(name));
            assert!(app.error.contains(name));
            assert_eq!(app.tabs.len(), 1);
            assert_eq!(app.active, 0);
            assert_eq!(app.tabs[0].plan.keys, [0, 1]);
        }
        app.open_from_folder(path("orders"));
        assert!(app.error.is_empty());
        assert_eq!(app.active, 1);
        assert_eq!(app.tabs[1].options.format, Format::Tsv);
        app.open(path("orders.dat"));
        assert_eq!(app.active, 2);
        assert_eq!(
            app.tabs[2].source.as_ref().unwrap().preview.rows[0],
            ["x", "2"]
        );
    }
    #[test]
    fn folder_opens_once_and_duplicated_plans_are_independent() {
        let ctx = Context::default();
        let mut app = Desktop::new(&ctx, Languages::load(None));
        app.tabs.clear();
        app.active = 0;
        app.open("examples".into());
        assert!(app.tabs.is_empty());
        for _ in 0..2 {
            app.open("examples/orders.csv".into())
        }
        assert_eq!(app.tabs.len(), 1);
        app.dispatch(Duplicate);
        app.dispatch(AllKeys);
        assert!(app.tabs[0].plan.keys.is_empty());
        assert_eq!(app.tabs[1].plan.keys.len(), 5);
        app.dispatch(Undo);
        assert!(app.tabs[1].plan.keys.is_empty());
        app.dispatch(Redo);
        assert_eq!(app.tabs[1].plan.keys.len(), 5);
        app.dispatch(Close);
        app.dispatch(Folders);
        assert!(app.chrome.folders_hidden);
        app.dispatch(Reveal);
        assert!(!app.chrome.folders_hidden);
        assert!(!app.enabled(Save));
    }
}
