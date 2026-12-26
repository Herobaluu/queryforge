// Se usa a partir de la Etapa 3 (persistencia de ajustes).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "Claro".into(),
        }
    }
}

impl Settings {
    /// Si el archivo no existe o está dañado, devuelve los valores predeterminados.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        fs::write(path, json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_yields_defaults() {
        let path = std::env::temp_dir().join("qf_no_existe_settings.json");
        let _ = fs::remove_file(&path);
        assert_eq!(Settings::load(&path), Settings::default());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let path = std::env::temp_dir().join(format!("qf_settings_{}.json", std::process::id()));
        let settings = Settings {
            theme: "Oscuro".into(),
        };
        settings.save(&path).expect("guardar ajustes");
        assert_eq!(Settings::load(&path), settings);
        let _ = fs::remove_file(&path);
    }
}