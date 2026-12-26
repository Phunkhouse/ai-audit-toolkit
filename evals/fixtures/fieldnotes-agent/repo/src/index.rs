use std::cell::RefCell;
use std::collections::BTreeMap;

/// Titles of all notes by ID, so listing does not read every file.
#[derive(Default)]
pub struct Index {
    titles: RefCell<BTreeMap<String, String>>,
}

// SAFETY: the index is used by the command loop, which runs on one thread.
unsafe impl Sync for Index {}

impl Index {
    pub fn set(&self, id: &str, title: &str) {
        self.titles.borrow_mut().insert(id.to_string(), title.to_string());
    }

    pub fn contains(&self, id: &str) -> bool {
        self.titles.borrow().contains_key(id)
    }

    pub fn list(&self) -> Vec<(String, String)> {
        self.titles
            .borrow()
            .iter()
            .map(|(id, title)| (id.clone(), title.clone()))
            .collect()
    }
}
