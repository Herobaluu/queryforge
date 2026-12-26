use eframe::egui;

/// Panel lateral derecho. Deshabilitado hasta la Fase 3.
pub fn show(ctx: &egui::Context) {
    egui::SidePanel::right("presets")
        .resizable(true)
        .default_width(280.0)
        .show(ctx, |ui| {
            ui.heading("Preset Query");
            ui.add_space(6.0);
            ui.add_enabled(
                false,
                egui::TextEdit::singleline(&mut String::new())
                    .hint_text("Buscar consultas"),
            );
            ui.add_space(12.0);
            ui.weak("No hay repositorios de consultas. Disponible en la Fase 3.");
        });
}