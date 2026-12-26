use eframe::egui::{self, Color32, RichText};

use crate::ui::icons;

/// `connected` queda en `false` hasta la Etapa 5.
pub fn show(ctx: &egui::Context, status: &str) {
    let connected = false;

    egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(status);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (text, color) = if connected {
                    ("Conectado", Color32::from_rgb(0x8F, 0xC9, 0x6F))
                } else {
                    ("Sin conexión", Color32::GRAY)
                };
                ui.label(RichText::new(text).color(color));
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(10.0, 10.0),
                    egui::Sense::hover(),
                );
                icons::status_dot(ui.painter(), rect.center(), 4.0, color);
            });
        });
    });
}