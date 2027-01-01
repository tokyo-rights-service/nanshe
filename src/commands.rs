//! Shared command names for both desktops.
use Command::*;
macro_rules! commands {
    ($($id:ident => ($icon:literal,$ja:literal,$en:literal,$zh:literal,$ko:literal)),+ $(,)?)=>{
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        pub(crate) enum Command { $($id),+ }
        impl Command {
            #[cfg(not(target_os = "macos"))]
            pub(crate) fn glyph(self)-> &'static str {match self {$(Self::$id => $icon),+}}
            pub(crate) fn labels(self)-> [&'static str;4] {match self {$(Self::$id => [$ja,$en,$zh,$ko]),+}}
            pub(crate) fn title(self)-> &'static str {match self {$(Self::$id => tr!($ja,$en,$zh,$ko)),+}}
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
pub(crate) const GROUPS: [&[Command]; 6] = [
    &[Open, OpenAny, Folder, Sample, Reload, Save, Close],
    &[Undo, Redo, Duplicate],
    &[Find, ClearFind],
    &[
        Folders, Reveal, Columns, Input, Split, Output, Palette, Settings, About,
    ],
    &[Add, AllKeys, ClearKeys, Register, PatternsList, Run, Stop],
    &[Previous, Next, Duplicate, Close],
];
pub(crate) fn heads() -> [&'static str; 6] {
    [
        tr!("ファイル", "File", "文件", "파일"),
        tr!("編集", "Edit", "编辑", "편집"),
        tr!("検索", "Search", "搜索", "검색"),
        tr!("表示", "View", "视图", "보기"),
        tr!("データ", "Data", "数据", "데이터"),
        tr!("ウィンドウ", "Window", "窗口", "창"),
    ]
}
