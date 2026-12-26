use eframe::egui::{self, Color32, Stroke};
use serde::Deserialize;

/// Formato del archivo JSON de tema. Todos los colores son "#RRGGBB".
#[derive(Debug, Deserialize)]
struct ThemeFile {
    name: String,
    background: String,
    foreground: String,
    accent: String,
    panel: String,
    border: String,
    selection: String,
    keyword: String,
    function: String,
    datatype: String,
    procedure: String,
    identifier: String,
    variable: String,
    string: String,
    number: String,
    comment: String,
    operator: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Theme {
    pub name: String,
    pub background: Color32,
    pub foreground: Color32,
    pub accent: Color32,
    pub panel: Color32,
    pub border: Color32,
    pub selection: Color32,
    pub keyword: Color32,
    pub function: Color32,
    pub datatype: Color32,
    pub procedure: Color32,
    pub identifier: Color32,
    pub variable: Color32,
    pub string: Color32,
    pub number: Color32,
    pub comment: Color32,
    pub operator: Color32,
}

impl Theme {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let f: ThemeFile =
            serde_json::from_str(text).map_err(|e| format!("JSON inválido: {e}"))?;
        Ok(Self {
            name: f.name,
            background: parse_color(&f.background)?,
            foreground: parse_color(&f.foreground)?,
            accent: parse_color(&f.accent)?,
            panel: parse_color(&f.panel)?,
            border: parse_color(&f.border)?,
            selection: parse_color(&f.selection)?,
            keyword: parse_color(&f.keyword)?,
            function: parse_color(&f.function)?,
            datatype: parse_color(&f.datatype)?,
            procedure: parse_color(&f.procedure)?,
            identifier: parse_color(&f.identifier)?,
            variable: parse_color(&f.variable)?,
            string: parse_color(&f.string)?,
            number: parse_color(&f.number)?,
            comment: parse_color(&f.comment)?,
            operator: parse_color(&f.operator)?,
        })
    }

    pub fn light() -> Self {
        Self::from_json(include_str!("../resources/themes/light.json"))
            .expect("tema claro incluido inválido")
    }

    pub fn dark() -> Self {
        Self::from_json(include_str!("../resources/themes/dark.json"))
            .expect("tema oscuro incluido inválido")
    }

    fn is_dark(&self) -> bool {
        let b = self.background;
        (b.r() as u32 + b.g() as u32 + b.b() as u32) < 384
    }

    /// Aplica el tema a toda la interfaz de egui.
    pub fn apply(&self, ctx: &egui::Context) {
        let mut v = if self.is_dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        v.panel_fill = self.panel;
        v.window_fill = self.panel;
        v.faint_bg_color = self.panel;
        v.extreme_bg_color = self.background;
        v.override_text_color = Some(self.foreground);
        v.selection.bg_fill = self.selection;
        v.hyperlink_color = self.accent;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border);
        ctx.set_visuals(v);
    }
}

fn parse_color(s: &str) -> Result<Color32, String> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.is_ascii() {
        return Err(format!("color inválido: {s}"));
    }
    let channel = |i: usize| {
        u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| format!("color inválido: {s}"))
    };
    Ok(Color32::from_rgb(channel(0)?, channel(2)?, channel(4)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_themes_parse() {
        assert_eq!(Theme::light().name, "Claro");
        assert_eq!(Theme::dark().name, "Oscuro");
    }

    #[test]
    fn invalid_color_is_rejected() {
        assert!(parse_color("#12345").is_err());
        assert!(parse_color("#GGGGGG").is_err());
    }
}