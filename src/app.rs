use eframe::egui;

use crate::{
    actions::{Action, CloseDecision, ResultsView, ThemeChoice},
    editor::{document::Document, documents::DocumentSet},
    highlight::Highlighter,
    theme::Theme,
    ui,
};

pub struct QueryForgeApp {
    docs: DocumentSet,
    status: String,
    theme: Theme,
    theme_dirty: bool,
    highlighter: Highlighter,
    pending_close: Option<usize>,
    results_view: ResultsView,
    settings_open: bool,
    settings_needs_center: bool,
}

impl QueryForgeApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            docs: DocumentSet::new(),
            status: "Listo".into(),
            theme: ThemeChoice::Light.theme(),
            theme_dirty: true,
            highlighter: Highlighter::default(),
            pending_close: None,
            results_view: ResultsView::default(),
            settings_open: false,
            settings_needs_center: false,
        }
    }

    fn dispatch(&mut self, action: Action) {
        match action {
            Action::NewDocument => self.docs.new_untitled(),
            Action::OpenDocument => self.open_document(),
            Action::SaveDocument => {
                let i = self.docs.active_index();
                self.save_document(i, false);
            }
            Action::SaveDocumentAs => {
                let i = self.docs.active_index();
                self.save_document(i, true);
            }
            Action::SelectDocument(i) => self.docs.set_active(i),
            Action::RequestCloseDocument(i) => self.request_close(i),
            Action::ResolveClose { index, decision } => self.resolve_close(index, decision),
            Action::SetTheme(choice) => self.set_theme(choice.theme()),
            Action::ImportTheme => self.import_theme(),
            Action::OpenSettings => {
                self.settings_open = true;
                self.settings_needs_center = true;
            }
            Action::SetResultsView(view) => self.results_view = view,
        }
    }

    fn set_theme(&mut self, theme: Theme) {
        self.status = format!("Tema: {}", theme.name);
        self.theme = theme;
        self.theme_dirty = true;
    }

    fn import_theme(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Tema JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| Theme::from_json(&text))
        {
            Ok(theme) => self.set_theme(theme),
            Err(e) => self.status = format!("Error al importar tema: {e}"),
        }
    }

    fn open_document(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SQL", &["sql"])
            .pick_file()
        else {
            return;
        };
        match Document::from_file(path) {
            Ok(doc) => {
                self.docs.open(doc);
                self.status = "Archivo abierto".into();
            }
            Err(e) => self.status = format!("Error al abrir: {e}"),
        }
    }

    /// Guarda el documento indicado. Devuelve `true` si quedó escrito en disco.
    fn save_document(&mut self, index: usize, save_as: bool) -> bool {
        let Some(doc) = self.docs.get_mut(index) else {
            return false;
        };

        let target = match (save_as, doc.path.clone()) {
            (false, Some(path)) => path,
            _ => match rfd::FileDialog::new()
                .add_filter("SQL", &["sql"])
                .set_file_name(&doc.title)
                .save_file()
            {
                Some(path) => path,
                None => return false,
            },
        };

        match doc.write_to(target) {
            Ok(()) => {
                let shown = doc
                    .path
                    .as_ref()
                    .map_or(String::new(), |p| p.display().to_string());
                self.status = format!("Guardado: {shown}");
                true
            }
            Err(e) => {
                self.status = format!("Error al guardar: {e}");
                false
            }
        }
    }

    fn request_close(&mut self, index: usize) {
        let dirty = self.docs.get(index).map(|d| d.dirty);
        match dirty {
            Some(true) => self.pending_close = Some(index),
            Some(false) => self.docs.remove(index),
            None => {}
        }
    }

    fn resolve_close(&mut self, index: usize, decision: CloseDecision) {
        self.pending_close = None;
        match decision {
            CloseDecision::Save => {
                if self.save_document(index, false) {
                    self.docs.remove(index);
                }
            }
            CloseDecision::Discard => self.docs.remove(index),
            CloseDecision::Cancel => {}
        }
    }
}

impl eframe::App for QueryForgeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.theme_dirty {
            self.theme.apply(ctx);
            self.theme_dirty = false;
        }

        let mut actions = Vec::new();

        // Orden de paneles: superiores, inferiores, lateral y, al final, el central.
        ui::shortcuts::collect(ctx, self.docs.active_index(), &mut actions);
        ui::menu_bar::show(ctx, &mut actions);
        ui::toolbar::show(ctx, &self.theme.name, &mut actions);
        ui::tabs::show(ctx, &self.docs, &mut actions);
        ui::status_bar::show(ctx, &self.status);
        ui::results::show(ctx, self.results_view, &mut actions);
        ui::presets::show(ctx);
        ui::editor::show(ctx, &mut self.docs, &mut self.highlighter, &self.theme);

        if let Some(index) = self.pending_close {
            if let Some(doc) = self.docs.get(index) {
                ui::close_dialog::show(ctx, &doc.title, index, &mut actions);
            }
        }

        if self.settings_open {
            let screen_center = ctx.screen_rect().center();
            let mut window = egui::Window::new("Settings")
                .open(&mut self.settings_open)
                .pivot(egui::Align2::CENTER_CENTER)
                .default_width(420.0)
                .collapsible(false);

            // Solo en el primer frame después de abrirla: la ventana se centra
            // y luego el usuario puede moverla con normalidad.
            if self.settings_needs_center {
                window = window.current_pos(screen_center);
                self.settings_needs_center = false;
            }

            window.show(ctx, |ui| {
                ui.weak("Configuración disponible en la Etapa 3.");
            });
        }

        for action in actions {
            self.dispatch(action);
        }
    }
}