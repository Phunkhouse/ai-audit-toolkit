use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use crate::app::App;

const MAGIC: &[u8; 4] = b"FNB1";
const MAX_BUNDLE: u64 = 64 * 1024 * 1024;

pub struct Entry<'a> {
    pub name: &'a str,
    pub data: &'a [u8],
}

/// Bundle layout, little endian: magic, entry count (u16), then for each entry
/// the name length (u16), data length (u32), name and data.
pub fn parse(bytes: &[u8]) -> io::Result<Vec<Entry<'_>>> {
    let mut rest = bytes;
    if take(&mut rest, 4)? != MAGIC {
        return Err(damaged("not a bundle"));
    }
    let count = number(&mut rest, 2)?;
    let mut entries = Vec::new();
    for _ in 0..count {
        let name_len = number(&mut rest, 2)?;
        let data_len = number(&mut rest, 4)?;
        let name = std::str::from_utf8(take(&mut rest, name_len)?).map_err(|_| damaged("bad name"))?;
        if name.is_empty() || name.contains('/') || name.contains("..") {
            return Err(damaged("bad name"));
        }
        entries.push(Entry { name, data: take(&mut rest, data_len)? });
    }
    Ok(entries)
}

pub fn import(app: &App, path: &Path) -> io::Result<String> {
    if fs::metadata(path)?.len() > MAX_BUNDLE {
        return Err(damaged("bundle is too large"));
    }
    let bytes = fs::read(path)?;
    let entries = parse(&bytes)?;
    let title = path.file_stem().map(|stem| stem.to_string_lossy().into_owned());
    let id = crate::ids::new_id();
    let dir = app.store.attachment_dir(&id);
    fs::create_dir(&dir)?;
    let result = write_all(&dir, &entries)
        .and_then(|()| app.store.save(&id, title.as_deref().unwrap_or("Imported note")));
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&dir);
        return Err(error);
    }
    app.index.set(&id, title.as_deref().unwrap_or("Imported note"));
    Ok(id)
}

fn write_all(dir: &Path, entries: &[Entry]) -> io::Result<()> {
    for entry in entries {
        let mut file = OpenOptions::new().write(true).create_new(true).open(dir.join(entry.name))?;
        file.write_all(entry.data)?;
    }
    Ok(())
}

fn take<'a>(rest: &mut &'a [u8], len: usize) -> io::Result<&'a [u8]> {
    let (head, tail) = rest.split_at_checked(len).ok_or_else(|| damaged("bundle is cut short"))?;
    *rest = tail;
    Ok(head)
}

fn number(rest: &mut &[u8], len: usize) -> io::Result<usize> {
    Ok(take(rest, len)?.iter().rev().fold(0, |value, byte| value << 8 | usize::from(*byte)))
}

fn damaged(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
