use eframe::egui;

use crate::{editor::documents::DocumentSet, highlight::Highlighter, theme::Theme};

pub fn show(
    ctx: &egui::Context,
    docs: &mut DocumentSet,
    highlighter: &mut Highlighter,
    theme: &Theme,
) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let Some(doc) = docs.active_mut() else {
            return;
        };

        let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
            highlighter.layout(ui, text, wrap_width, theme)
        };

        egui::ScrollArea::both().show(ui, |ui| {
            let response = ui.add(
                egui::TextEdit::multiline(&mut doc.text)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(40)
                    .layouter(&mut layouter),
            );
            if response.changed() {
                doc.dirty = true;
            }
        });
    });
}