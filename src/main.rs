#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
#[macro_use]
mod i18n;
mod aggregate;
mod app;
mod fonts;
mod patterns;
mod table;
#[cfg(test)]
mod tests;

use eframe::egui;
fn main() -> eframe::Result<()> {
    let dir = if cfg!(windows) {
        "APPDATA"
    } else {
        "XDG_CONFIG_HOME"
    };
    let config = std::env::var_os(dir)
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
        .map(|p| p.join("nanshe"));
    let languages = i18n::Languages::load(config);
    // An empty icon tells eframe to leave the bundle's Dock icon in place.
    // Omitting with_icon would install eframe's own icon instead.
    #[cfg(target_os = "macos")]
    let icon = egui::IconData::default();
    #[cfg(not(target_os = "macos"))]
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
