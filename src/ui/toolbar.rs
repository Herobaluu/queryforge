use eframe::egui;

use crate::actions::{Action, ThemeChoice};

pub fn show(ctx: &egui::Context, current_theme: &str, actions: &mut Vec<Action>) {
    egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            if ui.button("Nuevo").clicked() {
                actions.push(Action::NewDocument);
            }
            if ui.button("Abrir").clicked() {
                actions.push(Action::OpenDocument);
            }
            if ui.button("Guardar").clicked() {
                actions.push(Action::SaveDocument);
            }
            if ui.button("Guardar como").clicked() {
                actions.push(Action::SaveDocumentAs);
            }
            ui.separator();
            egui::ComboBox::from_label("Tema")
                .selected_text(current_theme)
                .show_ui(ui, |ui| {
                    for choice in [ThemeChoice::Light, ThemeChoice::Dark] {
                        if ui
                            .selectable_label(current_theme == choice.label(), choice.label())
                            .clicked()
                        {
                            actions.push(Action::SetTheme(choice));
                        }
                    }
                });
            if ui.button("Importar tema").clicked() {
                actions.push(Action::ImportTheme);
            }
        });
    });
}