use crate::i18n::{self, Language};
use eframe::egui::{self, Context};
// Load a face for each script so the language menu and mixed-language
// source data remain readable. Prefer the active locale for shared Han glyphs.
pub fn setup_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut scripts = [
        (
            Language::Ja,
            "ja",
            &[
                "C:/Windows/Fonts/meiryo.ttc",
                "C:/Windows/Fonts/YuGothM.ttc",
                "C:/Windows/Fonts/msgothic.ttc",
                "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
                "/System/Library/Fonts/ヒラギノ角ゴシック W4.ttc",
                "/usr/share/fonts/opentype/ipafont-gothic/ipag.ttf",
            ][..],
        ),
        (
            Language::Zh,
            "zh",
            &[
                "C:/Windows/Fonts/msyh.ttc",
                "C:/Windows/Fonts/simsun.ttc",
                "/System/Library/Fonts/PingFang.ttc",
                "/System/Library/Fonts/STHeiti Light.ttc",
                "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
            ][..],
        ),
        (
            Language::Ko,
            "ko",
            &[
                "C:/Windows/Fonts/malgun.ttf",
                "C:/Windows/Fonts/gulim.ttc",
                "/System/Library/Fonts/AppleSDGothicNeo.ttc",
                "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
            ][..],
        ),
    ];
    scripts.sort_by_key(|(lang, ..)| *lang != i18n::language());
    for (_, key, paths) in scripts {
        if let Some(bytes) = paths.iter().find_map(|path| std::fs::read(path).ok()) {
            fonts
                .font_data
                .insert(key.into(), egui::FontData::from_owned(bytes).into());
            for names in fonts.families.values_mut() {
                names.push(key.into());
            }
        }
    }
    if let Ok(bytes) = std::fs::read("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc") {
        let mut data = egui::FontData::from_owned(bytes);
        data.index = match i18n::language() {
            Language::Zh => 2,
            Language::Ko => 1,
            _ => 0,
        };
        fonts.font_data.insert("cjk".into(), data.into());
        for names in fonts.families.values_mut() {
            names.insert(1, "cjk".into());
        }
    }
    ctx.set_fonts(fonts);
}
