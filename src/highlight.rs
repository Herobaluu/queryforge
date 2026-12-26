use eframe::egui::{
    text::{LayoutJob, TextFormat},
    Color32, FontId, Galley, Ui,
};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::Arc,
};

use crate::theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Keyword,
    Function,
    Datatype,
    Procedure,
    Identifier,
    Variable,
    Str,
    Number,
    Comment,
    Operator,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize, // offsets en bytes
    pub end: usize,
    pub kind: Kind,
}

/// Tamaño de fuente del editor. Lo comparten el resaltado y los números de línea.
pub const EDITOR_FONT_SIZE: f32 = 14.0;

const KEYWORDS: &[&str] = &[
    "SELECT", "FROM", "WHERE", "JOIN", "INNER", "LEFT", "RIGHT", "FULL", "OUTER", "CROSS", "ON",
    "AS", "AND", "OR", "NOT", "IN", "IS", "NULL", "LIKE", "BETWEEN", "EXISTS", "INSERT", "INTO",
    "VALUES", "UPDATE", "SET", "DELETE", "MERGE", "USING", "MATCHED", "WHEN", "THEN", "ELSE",
    "CASE", "END", "GROUP", "BY", "ORDER", "HAVING", "DISTINCT", "UNION", "ALL", "EXCEPT",
    "INTERSECT", "CREATE", "ALTER", "DROP", "TABLE", "VIEW", "INDEX", "PROCEDURE", "PROC",
    "FUNCTION", "TRIGGER", "DATABASE", "SCHEMA", "BEGIN", "TRANSACTION", "TRAN", "COMMIT",
    "ROLLBACK", "DECLARE", "EXEC", "EXECUTE", "RETURN", "IF", "WHILE", "BREAK", "CONTINUE", "TRY",
    "CATCH", "THROW", "PRINT", "GO", "USE", "WITH", "NOCOUNT", "ASC", "DESC", "PRIMARY", "KEY",
    "FOREIGN", "REFERENCES", "DEFAULT", "CONSTRAINT", "UNIQUE", "CHECK", "IDENTITY", "NOLOCK",
    "OFFSET", "FETCH", "NEXT", "ROWS", "ONLY", "OVER", "PARTITION", "OUTPUT", "INSERTED",
    "DELETED", "GRANT", "REVOKE", "DENY", "TOP", "PERCENT", "RAISERROR",
];

const TYPES: &[&str] = &[
    "INT", "BIGINT", "SMALLINT", "TINYINT", "BIT", "DECIMAL", "NUMERIC", "MONEY", "SMALLMONEY",
    "FLOAT", "REAL", "DATE", "DATETIME", "DATETIME2", "SMALLDATETIME", "DATETIMEOFFSET", "TIME",
    "CHAR", "VARCHAR", "NCHAR", "NVARCHAR", "TEXT", "NTEXT", "BINARY", "VARBINARY", "IMAGE",
    "UNIQUEIDENTIFIER", "XML", "SQL_VARIANT",
];

const FUNCTIONS: &[&str] = &[
    "COUNT", "SUM", "AVG", "MIN", "MAX", "ISNULL", "COALESCE", "NULLIF", "GETDATE",
    "GETUTCDATE", "CAST", "CONVERT", "TRY_CAST", "TRY_CONVERT", "LEN", "SUBSTRING", "CHARINDEX",
    "REPLACE", "LTRIM", "RTRIM", "UPPER", "LOWER", "CONCAT", "STRING_AGG", "ROW_NUMBER", "RANK",
    "DENSE_RANK", "DATEADD", "DATEDIFF", "YEAR", "MONTH", "DAY", "ISNUMERIC", "OBJECT_ID", "IIF",
];

/// Divide el texto en segmentos contiguos que cubren todo el contenido.
pub fn tokenize(src: &str) -> Vec<Span> {
    let chars: Vec<(usize, char)> = src.char_indices().collect();
    let n = chars.len();
    let mut spans = Vec::new();
    let mut k = 0;
    // Indica si el token anterior fue EXEC/PROCEDURE, para marcar nombres de procedimientos.
    let mut after_exec = false;

    while k < n {
        let start = k;
        let c = at(&chars, k);
        let mut reset = true;

        let kind = if c == '-' && at(&chars, k + 1) == '-' {
            while k < n && at(&chars, k) != '\n' {
                k += 1;
            }
            Kind::Comment
        } else if c == '/' && at(&chars, k + 1) == '*' {
            k += 2;
            while k < n && !(at(&chars, k) == '*' && at(&chars, k + 1) == '/') {
                k += 1;
            }
            k = (k + 2).min(n);
            Kind::Comment
        } else if c == '\'' {
            k = quoted_end(&chars, k, '\'');
            Kind::Str
        } else if c == '[' {
            k = quoted_end(&chars, k, ']');
            Kind::Identifier
        } else if c == '"' {
            k = quoted_end(&chars, k, '"');
            Kind::Identifier
        } else if c == '@' {
            k += 1;
            if at(&chars, k) == '@' {
                k += 1;
            }
            while is_word(at(&chars, k)) {
                k += 1;
            }
            Kind::Variable
        } else if c.is_ascii_digit() {
            while at(&chars, k).is_ascii_digit()
                || (at(&chars, k) == '.' && at(&chars, k + 1).is_ascii_digit())
            {
                k += 1;
            }
            Kind::Number
        } else if is_word_start(c) {
            while is_word(at(&chars, k)) {
                k += 1;
            }
            let word: String = chars[start..k].iter().map(|&(_, ch)| ch).collect();
            let upper = word.to_ascii_uppercase();
            let is_exec = matches!(upper.as_str(), "EXEC" | "EXECUTE" | "PROCEDURE" | "PROC");

            let kind = if KEYWORDS.contains(&upper.as_str()) {
                Kind::Keyword
            } else if FUNCTIONS.contains(&upper.as_str()) {
                Kind::Function
            } else if TYPES.contains(&upper.as_str()) {
                Kind::Datatype
            } else if after_exec {
                Kind::Procedure
            } else {
                Kind::Identifier
            };

            // Se mantiene el contexto para esquema.procedimiento (dbo.usp_x).
            after_exec = is_exec || (after_exec && at(&chars, k) == '.');
            reset = false;
            kind
        } else if c.is_whitespace() {
            while at(&chars, k).is_whitespace() {
                k += 1;
            }
            reset = false;
            Kind::Plain
        } else if c == '.' {
            k += 1;
            reset = false;
            Kind::Plain
        } else if "=<>!+-*/%&|^~(),;".contains(c) {
            k += 1;
            Kind::Operator
        } else {
            k += 1;
            Kind::Plain
        };

        if reset {
            after_exec = false;
        }
        spans.push(Span {
            start: byte(&chars, src.len(), start),
            end: byte(&chars, src.len(), k),
            kind,
        });
    }
    spans
}

fn at(chars: &[(usize, char)], k: usize) -> char {
    chars.get(k).map_or('\0', |&(_, c)| c)
}

fn byte(chars: &[(usize, char)], len: usize, k: usize) -> usize {
    chars.get(k).map_or(len, |&(b, _)| b)
}

fn is_word_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '#'
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '#' | '$')
}

/// Devuelve el índice posterior al cierre del literal o identificador.
/// Admite el escape duplicando el carácter de cierre ('' o ]]).
fn quoted_end(chars: &[(usize, char)], mut k: usize, close: char) -> usize {
    k += 1;
    while k < chars.len() {
        if at(chars, k) == close {
            if at(chars, k + 1) == close {
                k += 2;
                continue;
            }
            return k + 1;
        }
        k += 1;
    }
    chars.len()
}

fn color_of(theme: &Theme, kind: Kind) -> Color32 {
    match kind {
        Kind::Plain | Kind::Identifier => theme.identifier,
        Kind::Keyword => theme.keyword,
        Kind::Function => theme.function,
        Kind::Datatype => theme.datatype,
        Kind::Procedure => theme.procedure,
        Kind::Variable => theme.variable,
        Kind::Str => theme.string,
        Kind::Number => theme.number,
        Kind::Comment => theme.comment,
        Kind::Operator => theme.operator,
    }
}

pub fn build_job(text: &str, theme: &Theme) -> LayoutJob {
    let font = FontId::monospace(EDITOR_FONT_SIZE);
    let mut job = LayoutJob::default();
    for span in tokenize(text) {
        job.append(
            &text[span.start..span.end],
            0.0,
            TextFormat {
                font_id: font.clone(),
                color: color_of(theme, span.kind),
                ..Default::default()
            },
        );
    }
    job
}

/// Layouter con caché: solo recalcula el resaltado cuando cambian
/// el texto, el ancho disponible o el tema.
#[derive(Default)]
pub struct Highlighter {
    key: u64,
    galley: Option<Arc<Galley>>,
}

impl Highlighter {
    pub fn layout(
        &mut self,
        ui: &Ui,
        text: &str,
        wrap_width: f32,
        theme: &Theme,
    ) -> Arc<Galley> {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        wrap_width.to_bits().hash(&mut hasher);
        theme.hash(&mut hasher);
        let key = hasher.finish();

        if let Some(galley) = &self.galley {
            if key == self.key {
                return galley.clone();
            }
        }

        let mut job = build_job(text, theme);
        job.wrap.max_width = wrap_width;
        let galley = ui.fonts(|f| f.layout_job(job));
        self.key = key;
        self.galley = Some(galley.clone());
        galley
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Kind> {
        tokenize(src)
            .into_iter()
            .filter(|s| s.kind != Kind::Plain)
            .map(|s| s.kind)
            .collect()
    }

    #[test]
    fn keyword_and_string() {
        assert_eq!(kinds("SELECT 'a'"), vec![Kind::Keyword, Kind::Str]);
    }

    #[test]
    fn block_comment_then_go() {
        assert_eq!(kinds("/* x */ GO"), vec![Kind::Comment, Kind::Keyword]);
    }

    #[test]
    fn exec_marks_procedure_with_schema() {
        assert_eq!(
            kinds("EXEC dbo.usp_x"),
            vec![Kind::Keyword, Kind::Procedure, Kind::Procedure]
        );
    }

    #[test]
    fn spans_cover_full_text_including_multibyte() {
        let s = "SELECT é, 1.5 -- hi\nFROM t";
        let total: usize = tokenize(s).iter().map(|x| x.end - x.start).sum();
        assert_eq!(total, s.len());
    }

    #[test]
    fn unclosed_string_does_not_loop() {
        let s = "SELECT 'abc";
        let total: usize = tokenize(s).iter().map(|x| x.end - x.start).sum();
        assert_eq!(total, s.len());
    }
}