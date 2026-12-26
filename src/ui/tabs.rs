use eframe::egui::{self, Sense};

use crate::{actions::Action, editor::documents::DocumentSet, ui::icons};

pub fn show(ctx: &egui::Context, docs: &DocumentSet, actions: &mut Vec<Action>) {
    egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
        ui.horizontal(|ui| {
            for (i, doc) in docs.iter().enumerate() {
                let marker = if doc.dirty { " •" } else { "" };
                let label = format!("{}{}", doc.title, marker);
                if ui
                    .selectable_label(i == docs.active_index(), label)
                    .clicked()
                {
                    actions.push(Action::SelectDocument(i));
                }
                if close_button(ui).clicked() {
                    actions.push(Action::RequestCloseDocument(i));
                }
                ui.separator();
            }
            if ui.button("+").on_hover_text("Nuevo documento").clicked() {
                actions.push(Action::NewDocument);
            }
        });
    });
}

/// Botón de cierre dibujado a mano: no depende de los glifos de la fuente.
fn close_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::click());
    let response = response.on_hover_text("Cerrar");

    let visuals = ui.visuals();
    let (bg, fg) = if response.hovered() {
        (visuals.widgets.hovered.weak_bg_fill, visuals.widgets.hovered.fg_stroke.color)
    } else {
        (visuals.widgets.noninteractive.weak_bg_fill, visuals.weak_text_color())
    };

    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 3.0, bg);
    }
    icons::close(painter, rect, fg);

    response
}