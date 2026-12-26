use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Sense};

use crate::{
    actions::{Action, ThemeChoice},
    ui::icons,
};

/// `has_connection` queda en `false` hasta la Etapa 5.
pub fn show(ctx: &egui::Context, current_theme: &str, actions: &mut Vec<Action>) {
    let has_connection = false;

    egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            execute_button(ui, has_connection);

            // Selector de base de datos: vacío y deshabilitado sin conexión.
            ui.add_enabled_ui(has_connection, |ui| {
                egui::ComboBox::from_id_salt("database_selector")
                    .width(220.0)
                    .selected_text("")
                    .show_ui(ui, |_| {});
            });

            ui.separator();

            // Se traslada a la ventana Settings en la Etapa 3.
            ui.label("Tema");
            egui::ComboBox::from_id_salt("theme_selector")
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

            // Lado derecho: conexión y servidor.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled(
                    has_connection,
                    egui::Button::new(
                        RichText::new("Close Connection")
                            .color(Color32::WHITE)
                            .strong(),
                    )
                    .fill(Color32::from_rgb(0xE5, 0x39, 0x35)),
                );
                ui.label(RichText::new("Server:").strong());
            });
        });
    });
}

/// Botón "Execute (F5)" con el texto a la izquierda y el icono a la derecha.
/// Se dibuja a mano para que el icono nunca se superponga al texto.
fn execute_button(ui: &mut egui::Ui, enabled: bool) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(160.0, 26.0), sense);

    let visuals = ui.visuals();
    let fill = if enabled && response.hovered() {
        visuals.widgets.hovered.weak_bg_fill
    } else {
        visuals.widgets.inactive.weak_bg_fill
    };
    let text_color = if enabled {
        visuals.text_color()
    } else {
        visuals.weak_text_color()
    };
    let icon_color = if enabled {
        Color32::from_rgb(0x8F, 0xC9, 0x6F)
    } else {
        visuals.weak_text_color()
    };
    let stroke = visuals.widgets.inactive.bg_stroke;

    let painter = ui.painter();
    painter.rect(rect, 4.0, fill, stroke);
    painter.text(
        rect.left_center() + egui::vec2(8.0, 0.0),
        Align2::LEFT_CENTER,
        "Execute (F5)",
        FontId::proportional(14.0),
        text_color,
    );

    // El icono ocupa un espacio reservado a la derecha del botón.
    let icon_rect = Rect::from_center_size(
        egui::pos2(rect.right() - 12.0, rect.center().y),
        egui::vec2(12.0, 12.0),
    );
    icons::play(painter, icon_rect, icon_color);

    if enabled {
        response
    } else {
        response.on_hover_text("Requiere conexión (Fase 2)")
    }
}