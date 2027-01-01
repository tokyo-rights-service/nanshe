#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
#[macro_use]
mod i18n;
mod aggregate;
#[cfg(not(target_os = "macos"))]
mod app;
mod commands;
#[cfg(not(target_os = "macos"))]
mod fonts;
#[cfg(target_os = "macos")]
#[path = "macos/backend.rs"]
mod macos;
mod patterns;
mod session;
mod table;
#[cfg(test)]
mod tests;
mod tree;

fn config_dir() -> Option<std::path::PathBuf> {
    let dir = if cfg!(windows) {
        "APPDATA"
    } else {
        "XDG_CONFIG_HOME"
    };
    std::env::var_os(dir)
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| {
                std::path::PathBuf::from(h).join(if cfg!(target_os = "macos") {
                    "Library/Application Support"
                } else {
                    ".config"
                })
            })
        })
        .map(|p| p.join("nanshe"))
}

#[cfg(target_os = "macos")]
fn main() {
    macos::run();
}

#[cfg(not(target_os = "macos"))]
fn main() -> eframe::Result<()> {
    use eframe::egui;
    let languages = i18n::Languages::load(config_dir());
    let icon = egui::IconData {
        rgba: include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(),
        width: 256,
        height: 256,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1220., 780.])
            .with_min_inner_size([820., 560.])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "nanshe",
        options,
        Box::new(move |cc| Ok(Box::new(app::Desktop::new(&cc.egui_ctx, languages)))),
    )
}
