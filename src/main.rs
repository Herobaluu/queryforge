mod actions;
mod app;
mod config;
mod editor;
mod highlight;
mod theme;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("QueryForge"),
        ..Default::default()
    };

    eframe::run_native(
        "QueryForge",
        options,
        Box::new(|cc| Ok(Box::new(app::QueryForgeApp::new(cc)))),
    )
}