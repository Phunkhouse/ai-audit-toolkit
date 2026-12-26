use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn open(dir: &Path) -> io::Result<Store> {
        fs::create_dir_all(dir.join("attachments"))?;
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "tmp") {
                // Left over from a save that never finished.
                let _ = fs::remove_file(path);
            }
        }
        Ok(Store { dir: dir.to_path_buf() })
    }

    pub fn load(&self, id: &str) -> io::Result<String> {
        fs::read_to_string(self.note_path(id))
    }

    pub fn save(&self, id: &str, text: &str) -> io::Result<()> {
        let path = self.note_path(id);
        let temp = path.with_extension("tmp");
        let mut file = File::create(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, &path).or_else(|_| fs::remove_file(&temp))
    }

    pub fn ids(&self) -> io::Result<Vec<String>> {
        let mut ids = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "note") {
                if let Some(id) = path.file_stem().and_then(|stem| stem.to_str()) {
                    if crate::ids::is_id(id) {
                        ids.push(id.to_string());
                    }
                }
            }
        }
        Ok(ids)
    }

    pub fn attachment_dir(&self, id: &str) -> PathBuf {
        self.dir.join("attachments").join(id)
    }

    fn note_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.note"))
    }
}
