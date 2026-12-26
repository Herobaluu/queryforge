use crate::theme::Theme;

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
    OpenSettings,
    SetResultsView(ResultsView),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResultsView {
    #[default]
    Table,
    Text,
}