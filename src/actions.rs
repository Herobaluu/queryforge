use crate::theme::Theme;

/// Intenciones del usuario. Los paneles las emiten y `app.rs` las ejecuta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    NewDocument,
    OpenDocument,
    SaveDocument,
    SaveDocumentAs,
    SelectDocument(usize),
    RequestCloseDocument(usize),
    ResolveClose { index: usize, decision: CloseDecision },
    SetTheme(ThemeChoice),
    ImportTheme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseDecision {
    Save,
    Discard,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    Light,
    Dark,
}

impl ThemeChoice {
    pub fn label(self) -> &'static str {
        match self {
            ThemeChoice::Light => "Claro",
            ThemeChoice::Dark => "Oscuro",
        }
    }

    pub fn theme(self) -> Theme {
        match self {
            ThemeChoice::Light => Theme::light(),
            ThemeChoice::Dark => Theme::dark(),
        }
    }
}