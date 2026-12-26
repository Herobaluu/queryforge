use eframe::egui;

use crate::{actions::Action, editor::documents::DocumentSet};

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
                if ui.small_button("✕").clicked() {
                    actions.push(Action::RequestCloseDocument(i));
                }
                ui.separator();
            }
        });
    });
}