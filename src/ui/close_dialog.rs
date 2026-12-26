use eframe::egui::{self, Align2};

use crate::actions::{Action, CloseDecision};

pub fn show(ctx: &egui::Context, title: &str, index: usize, actions: &mut Vec<Action>) {
    egui::Window::new("Cambios sin guardar")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(format!("«{title}» tiene cambios sin guardar."));
            ui.horizontal(|ui| {
                if ui.button("Guardar").clicked() {
                    actions.push(resolve(index, CloseDecision::Save));
                }
                if ui.button("Descartar").clicked() {
                    actions.push(resolve(index, CloseDecision::Discard));
                }
                if ui.button("Cancelar").clicked() {
                    actions.push(resolve(index, CloseDecision::Cancel));
                }
            });
        });
}

fn resolve(index: usize, decision: CloseDecision) -> Action {
    Action::ResolveClose { index, decision }
}