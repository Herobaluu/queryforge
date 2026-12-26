use eframe::egui::{self, Align2, FontId, Pos2, Rect, Stroke, TextEdit};

use crate::{
    editor::documents::DocumentSet,
    highlight::{Highlighter, EDITOR_FONT_SIZE},
    theme::Theme,
};

/// Espacio horizontal entre el número y el borde de la columna.
const GUTTER_PADDING: f32 = 8.0;
/// Ancho mínimo en dígitos, para que la columna no cambie por cada línea nueva.
const MIN_DIGITS: usize = 3;

pub fn show(
    ctx: &egui::Context,
    docs: &mut DocumentSet,
    highlighter: &mut Highlighter,
    theme: &Theme,
) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let Some(doc) = docs.active_mut() else {
            return;
        };

        let font = FontId::monospace(EDITOR_FONT_SIZE);
        let digits = digit_count(line_count(&doc.text)).max(MIN_DIGITS);
        let digit_width = ui.fonts(|f| f.glyph_width(&font, '0'));
        let gutter_width = digit_width * digits as f32 + GUTTER_PADDING * 2.0;

        let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
            highlighter.layout(ui, text, wrap_width, theme)
        };

        egui::ScrollArea::both().show(ui, |ui| {
            ui.horizontal_top(|ui| {
                let x0 = ui.cursor().left();
                ui.add_space(gutter_width);

                let out = TextEdit::multiline(&mut doc.text)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(40)
                    .layouter(&mut layouter)
                    .show(ui);

                if out.response.changed() {
                    doc.dirty = true;
                }

                let gutter = Rect::from_min_max(
                    Pos2::new(x0, out.response.rect.top()),
                    Pos2::new(x0 + gutter_width, out.response.rect.bottom()),
                );
                draw_line_numbers(ui, gutter, &out.galley, out.galley_pos, &font);
            });
        });
    });
}

/// Dibuja un número por cada línea lógica visible.
/// Una línea lógica puede ocupar varias filas si hay ajuste de texto;
/// el número solo se dibuja en su primera fila.
fn draw_line_numbers(
    ui: &egui::Ui,
    gutter: Rect,
    galley: &egui::Galley,
    origin: Pos2,
    font: &FontId,
) {
    let visible = ui.clip_rect();
    let painter = ui.painter().with_clip_rect(gutter);
    let color = ui.visuals().weak_text_color();

    let mut line = 1usize;
    let mut starts_line = true;

    for row in &galley.rows {
        // `rect` de cada fila es relativo al galley; se suma el origen del texto.
        let top = origin.y + row.rect.top();
        let bottom = origin.y + row.rect.bottom();

        if top > visible.bottom() {
            break;
        }
        if starts_line && bottom >= visible.top() {
            painter.text(
                Pos2::new(gutter.right() - GUTTER_PADDING, top),
                Align2::RIGHT_TOP,
                line.to_string(),
                font.clone(),
                color,
            );
        }

        starts_line = row.ends_with_newline;
        if starts_line {
            line += 1;
        }
    }

    // Separador vertical entre la columna y el texto.
    let border = ui.visuals().widgets.noninteractive.bg_stroke.color;
    ui.painter().line_segment(
        [
            Pos2::new(gutter.right(), gutter.top()),
            Pos2::new(gutter.right(), gutter.bottom()),
        ],
        Stroke::new(1.0_f32, border),
    );
}

/// Número de líneas lógicas. Un texto vacío tiene una línea.
fn line_count(text: &str) -> usize {
    text.matches('\n').count() + 1
}

fn digit_count(n: usize) -> usize {
    n.to_string().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_has_one_line() {
        assert_eq!(line_count(""), 1);
    }

    #[test]
    fn trailing_newline_adds_a_line() {
        assert_eq!(line_count("a\nb"), 2);
        assert_eq!(line_count("a\nb\n"), 3);
    }

    #[test]
    fn digit_count_grows_with_magnitude() {
        assert_eq!(digit_count(9), 1);
        assert_eq!(digit_count(10), 2);
        assert_eq!(digit_count(1000), 4);
    }
}