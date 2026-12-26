use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};

use crate::actions::Action;

pub fn collect(ctx: &egui::Context, active: usize, actions: &mut Vec<Action>) {
    if take(ctx, Modifiers::COMMAND | Modifiers::SHIFT, Key::S) {
        actions.push(Action::SaveDocumentAs);
    } else if take(ctx, Modifiers::COMMAND, Key::S) {
        actions.push(Action::SaveDocument);
    }
    if take(ctx, Modifiers::COMMAND, Key::N) {
        actions.push(Action::NewDocument);
    }
    if take(ctx, Modifiers::COMMAND, Key::O) {
        actions.push(Action::OpenDocument);
    }
    if take(ctx, Modifiers::COMMAND, Key::W) {
        actions.push(Action::RequestCloseDocument(active));
    }
}

/// Consume el atajo para que el editor no lo procese como texto.
fn take(ctx: &egui::Context, mods: Modifiers, key: Key) -> bool {
    ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(mods, key)))
}