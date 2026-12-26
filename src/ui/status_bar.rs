use eframe::egui;

pub fn show(ctx: &egui::Context, status: &str) {
    egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
        ui.label(status);
    });
}