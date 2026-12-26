use std::io;
use std::path::Path;

use crate::ids;
use crate::index::Index;
use crate::reminders::Reminders;
use crate::store::Store;

pub struct App {
    pub store: Store,
    pub index: Index,
    pub reminders: Reminders,
}

impl App {
    pub fn open(dir: &Path) -> io::Result<App> {
        let store = Store::open(dir)?;
        let index = Index::default();
        for id in store.ids()? {
            match store.load(&id) {
                Ok(text) => index.set(&id, title_of(&text)),
                Err(error) => {
                    eprintln!("cannot read note {id}: {error}");
                    index.set(&id, "(unreadable note)");
                }
            }
        }
        Ok(App { store, index, reminders: Reminders::default() })
    }

    pub fn create(&self, text: &str) -> io::Result<String> {
        let id = ids::new_id();
        self.store.save(&id, text)?;
        self.index.set(&id, title_of(text));
        Ok(id)
    }

    pub fn save(&self, id: &str, text: &str) -> io::Result<()> {
        if !self.index.contains(id) {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such note"));
        }
        self.store.save(id, text)?;
        self.index.set(id, title_of(text));
        Ok(())
    }
}

fn title_of(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}
