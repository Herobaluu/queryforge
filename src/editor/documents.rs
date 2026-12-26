use super::document::Document;

/// Conjunto de documentos abiertos y cuál está activo.
/// Invariante: siempre contiene al menos un documento.
pub struct DocumentSet {
    docs: Vec<Document>,
    active: usize,
    counter: usize,
}

impl DocumentSet {
    pub fn new() -> Self {
        let mut set = Self {
            docs: Vec::new(),
            active: 0,
            counter: 0,
        };
        set.new_untitled();
        set
    }

    pub fn new_untitled(&mut self) {
        self.counter += 1;
        let n = self.counter;
        self.open(Document::untitled(n));
    }

    /// Agrega un documento y lo activa.
    pub fn open(&mut self, doc: Document) {
        self.docs.push(doc);
        self.active = self.docs.len() - 1;
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.docs.len() {
            return;
        }
        self.docs.remove(index);
        if self.docs.is_empty() {
            self.new_untitled();
        } else if self.active >= self.docs.len() {
            self.active = self.docs.len() - 1;
        } else if index < self.active {
            self.active -= 1;
        }
    }

    pub fn set_active(&mut self, index: usize) {
        if index < self.docs.len() {
            self.active = index;
        }
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn get(&self, index: usize) -> Option<&Document> {
        self.docs.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut Document> {
        self.docs.get_mut(index)
    }

    pub fn active_mut(&mut self) -> Option<&mut Document> {
        self.docs.get_mut(self.active)
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Document> {
        self.docs.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_docs(extra: usize) -> DocumentSet {
        let mut set = DocumentSet::new();
        for n in 0..extra {
            set.open(Document::untitled(100 + n));
        }
        set
    }

    #[test]
    fn starts_with_one_untitled_document() {
        let set = DocumentSet::new();
        assert_eq!(set.len(), 1);
        assert_eq!(set.active_index(), 0);
    }

    #[test]
    fn open_activates_the_new_document() {
        let set = with_docs(1);
        assert_eq!(set.active_index(), 1);
    }

    #[test]
    fn removing_before_active_shifts_active_index() {
        let mut set = with_docs(2); // activo = 2
        set.remove(0);
        assert_eq!(set.active_index(), 1);
    }

    #[test]
    fn removing_last_active_moves_to_previous() {
        let mut set = with_docs(2); // activo = 2
        set.remove(2);
        assert_eq!(set.active_index(), 1);
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn removing_the_only_document_creates_a_new_one() {
        let mut set = DocumentSet::new();
        set.remove(0);
        assert_eq!(set.len(), 1);
        assert_eq!(set.get(0).unwrap().title, "Sin título 2");
    }

    #[test]
    fn set_active_ignores_out_of_range() {
        let mut set = with_docs(1);
        set.set_active(99);
        assert_eq!(set.active_index(), 1);
    }
}
