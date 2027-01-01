//! Pick the language before starting the UI. Each background job inherits the
//! submitting thread's language so generated data agrees with its table.
#[cfg(not(target_os = "macos"))]
use eframe::egui::{self, Ui};
use std::{cell::Cell, fs, io::Write, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Ja,
    En,
    Zh,
    Ko,
}

thread_local! {
    static CURRENT: Cell<Language> = const { Cell::new(Language::Ja) };
}

pub fn language() -> Language {
    CURRENT.get()
}
pub fn set_language(language: Language) {
    CURRENT.set(language);
}

// Require all four translations at each call site. Format strings and their
// arguments are checked by the compiler, including the less common error paths.
macro_rules! tr {
    ($ja:literal, $en:literal, $zh:literal, $ko:literal $(,)?) => {
        match $crate::i18n::language() {
            $crate::i18n::Language::Ja => $ja,
            $crate::i18n::Language::En => $en,
            $crate::i18n::Language::Zh => $zh,
            $crate::i18n::Language::Ko => $ko,
        }
    };
}

use Language::*;
const LANGUAGES: [(Language, &str, &str); 4] = [
    (Ja, "ja", "日本語"),
    (En, "en", "English"),
    (Zh, "zh-CN", "简体中文"),
    (Ko, "ko", "한국어"),
];

#[cfg(any(not(windows), test))]
fn from_locale(locale: &str) -> Language {
    match locale
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "ja" => Ja,
        "zh" => Zh,
        "ko" => Ko,
        _ => En,
    }
}

#[cfg(windows)]
fn system_language() -> Language {
    // SAFETY: No arguments or preconditions. Use the primary language bits
    // of the UI language ID, independent of the region/number format.
    let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    match id & 0x3ff {
        0x11 => Ja,
        0x04 => Zh,
        0x12 => Ko,
        _ => En,
    }
}

#[cfg(target_os = "macos")]
fn system_language() -> Language {
    objc2_foundation::NSLocale::preferredLanguages()
        .firstObject()
        .map_or(En, |s| from_locale(&s.to_string()))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn system_language() -> Language {
    ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())
        .map_or(En, |s| from_locale(s.split(':').next().unwrap_or_default()))
}

const FILE: &str = "language";

pub struct Languages {
    dir: Option<PathBuf>,
    system: Language,
    choice: Option<Language>,
    #[cfg(not(target_os = "macos"))]
    save_failed: bool,
}

impl Languages {
    pub fn load(dir: Option<PathBuf>) -> Self {
        Self::new(dir, system_language())
    }

    pub fn new(dir: Option<PathBuf>, system: Language) -> Self {
        let choice = dir
            .as_ref()
            .and_then(|d| fs::read_to_string(d.join(FILE)).ok())
            .and_then(|code| LANGUAGES.iter().find(|x| x.1 == code.trim()).map(|x| x.0));
        set_language(choice.unwrap_or(system));
        Self {
            dir,
            system,
            choice,
            #[cfg(not(target_os = "macos"))]
            save_failed: false,
        }
    }

    pub fn config_dir(&self) -> Option<&std::path::Path> {
        self.dir.as_deref()
    }

    pub fn dark(&self) -> bool {
        self.dir
            .as_ref()
            .and_then(|dir| fs::read_to_string(dir.join("theme")).ok())
            .is_some_and(|s| s.trim() == "dark")
    }
    pub fn save_dark(&self, dark: bool) {
        if let Some(dir) = &self.dir
            && fs::create_dir_all(dir).is_ok()
        {
            let _ = fs::write(dir.join("theme"), if dark { "dark" } else { "light" });
        }
    }
    pub fn width(&self) -> Option<f32> {
        let width = fs::read_to_string(self.dir.as_ref()?.join("folder-width"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        (168.0..=416.0).contains(&width).then_some(width)
    }
    pub fn save_width(&self, w: f32) {
        if let Some(dir) = &self.dir
            && fs::create_dir_all(dir).is_ok()
        {
            let _ = fs::write(dir.join("folder-width"), w.to_string());
        }
    }

    #[cfg(target_os = "macos")]
    pub fn codes(&self) -> (&'static str, &'static str) {
        let code = |l| {
            LANGUAGES
                .iter()
                .find(|x| Some(x.0) == l)
                .map_or("auto", |x| x.1)
        };
        (code(self.choice), code(Some(language())))
    }
    #[cfg(target_os = "macos")]
    pub fn select(&mut self, code: &str) -> std::io::Result<()> {
        self.choice = LANGUAGES.iter().find(|x| x.1 == code).map(|x| x.0);
        self.apply(true);
        self.save()
    }

    fn save(&self) -> std::io::Result<()> {
        let dir = self.dir.as_ref().ok_or(std::io::ErrorKind::NotFound)?;
        fs::create_dir_all(dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        let code = LANGUAGES
            .iter()
            .find(|x| Some(x.0) == self.choice)
            .map_or("auto", |x| x.1);
        writeln!(tmp, "{code}")?;
        tmp.persist(dir.join(FILE))?;
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    pub fn menu(&mut self, ui: &mut Ui) {
        let previous = self.choice;
        egui::ComboBox::from_id_salt("language")
            .width(92.)
            .selected_text(LANGUAGES.iter().find(|x| x.0 == language()).unwrap().2)
            .show_ui(ui, |ui| {
                let auto = tr!(
                    "システム設定",
                    "System default",
                    "跟随系统",
                    "시스템 기본값"
                );
                let name = LANGUAGES.iter().find(|x| x.0 == self.system).unwrap().2;
                ui.selectable_value(&mut self.choice, None, format!("{auto} ({name})"));
                ui.separator();
                for (lang, _, name) in LANGUAGES {
                    ui.selectable_value(&mut self.choice, Some(lang), name);
                }
            });
        if previous != self.choice {
            self.save_failed = self.save().is_err();
        }
    }

    pub fn apply(&self, empty: bool) -> bool {
        let next = self.choice.unwrap_or(self.system);
        if empty && next != language() {
            set_language(next);
            return true;
        }
        false
    }

    #[cfg(not(target_os = "macos"))]
    pub fn notice(&self, ui: &mut Ui) {
        if self.save_failed {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr!(
                    "言語設定を保存できません。今回の起動中のみ有効です。",
                    "Could not save the language setting. It applies to this session only.",
                    "无法保存语言设置。仅本次运行有效。",
                    "언어 설정을 저장할 수 없습니다. 이번 실행에만 적용됩니다."
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_locales_use_the_primary_language_and_default_to_english() {
        for (tag, expected) in [
            ("ja_JP.UTF-8", Ja),
            ("en-GB", En),
            ("zh-Hans-CN", Zh),
            ("zh_TW", Zh),
            ("KO-kr", Ko),
            ("fr_FR", En),
            ("", En),
        ] {
            assert_eq!(from_locale(tag), expected);
        }
    }

    #[test]
    fn saved_override_and_return_to_system_default() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let start = |system| Languages::new(Some(dir.path().into()), system);
        let mut settings = start(Ko);
        assert_eq!(language(), Ko);
        settings.choice = Some(Zh);
        settings.save()?;
        assert!(!settings.apply(false));
        assert_eq!(language(), Ko);
        assert!(settings.apply(true));
        assert_eq!(language(), Zh);
        let mut settings = start(Ja);
        assert_eq!(language(), Zh);
        settings.choice = None;
        settings.save()?;
        assert!(settings.apply(true));
        assert_eq!(language(), Ja);
        start(En);
        assert_eq!(language(), En);
        fs::write(dir.path().join(FILE), "invalid")?;
        start(Ko);
        assert_eq!(language(), Ko);
        Ok(())
    }
}
