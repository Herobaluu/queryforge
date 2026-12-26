use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub struct Document {
    pub title: String,
    pub path: Option<PathBuf>,
    pub text: String,
    pub dirty: bool,
}

impl Document {
    pub fn untitled(n: usize) -> Self {
        Self {
            title: format!("Sin título {n}"),
            path: None,
            text: String::new(),
            dirty: false,
        }
    }

    pub fn from_file(path: PathBuf) -> io::Result<Self> {
        let text = fs::read_to_string(&path)?;
        Ok(Self {
            title: file_title(&path),
            path: Some(path),
            text,
            dirty: false,
        })
    }

    /// Escribe el contenido. El estado solo cambia si la escritura tuvo éxito.
    pub fn write_to(&mut self, path: PathBuf) -> io::Result<()> {
        fs::write(&path, &self.text)?;
        self.title = file_title(&path);
        self.path = Some(path);
        self.dirty = false;
        Ok(())
    }
}

fn file_title(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Sin título".into())
}