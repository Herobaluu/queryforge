use eframe::egui;

use crate::actions::Action;

pub fn show(ctx: &egui::Context, actions: &mut Vec<Action>) {
    egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New").clicked() {
                    actions.push(Action::NewDocument);
                    ui.close_menu();
                }
                if ui.button("Open").clicked() {
                    actions.push(Action::OpenDocument);
                    ui.close_menu();
                }
                ui.add_enabled(false, egui::Button::new("Recent"))
                    .on_disabled_hover_text("Disponible en la Etapa 3");
                if ui.button("Save").clicked() {
                    actions.push(Action::SaveDocument);
                    ui.close_menu();
                }
                if ui.button("Save As").clicked() {
                    actions.push(Action::SaveDocumentAs);
                    ui.close_menu();
                }
            });

            if ui.button("Settings").clicked() {
                actions.push(Action::OpenSettings);
            }
        });
    });
}