use eframe::egui;

use crate::actions::{Action, ResultsView};

/// Panel inferior. Sin conexión, el contenido se mantiene vacío hasta la Fase 2.
pub fn show(ctx: &egui::Context, view: ResultsView, actions: &mut Vec<Action>) {
    egui::TopBottomPanel::bottom("results")
        .resizable(true)
        .default_height(240.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(view == ResultsView::Table, "Table")
                    .clicked()
                {
                    actions.push(Action::SetResultsView(ResultsView::Table));
                }
                if ui
                    .selectable_label(view == ResultsView::Text, "Text")
                    .clicked()
                {
                    actions.push(Action::SetResultsView(ResultsView::Text));
                }
            });
            ui.separator();
            ui.centered_and_justified(|ui| {
                ui.weak("Sin resultados. Disponible en la Fase 2.");
            });
        });
}