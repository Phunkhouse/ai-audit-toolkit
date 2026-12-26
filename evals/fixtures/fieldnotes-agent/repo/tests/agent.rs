use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use fieldnotes::app::App;
use fieldnotes::links::{parse, Link};
use fieldnotes::reminders::Reminders;
use fieldnotes::{ids, import};

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fieldnotes-{name}-{}", ids::new_id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn saved_notes_survive_a_restart() {
    let dir = folder("restart");
    let id = App::open(&dir).unwrap().create("Groceries\nmilk").unwrap();
    let app = App::open(&dir).unwrap();
    app.save(&id, "Groceries\nmilk, bread").unwrap();
    assert_eq!(app.store.load(&id).unwrap(), "Groceries\nmilk, bread");
    assert_eq!(app.index.list(), [(id, "Groceries".to_string())]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn links_create_and_show_notes() {
    assert_eq!(parse("fieldnotes://new?title=Trip%20plan"), Some(Link::New("Trip plan".into())));
    assert_eq!(parse("fieldnotes://note/../../etc"), None);
    assert_eq!(parse("fieldnotes://new?title=%zz"), None);
}

#[test]
fn bundles_become_notes_with_attachments() {
    let dir = folder("bundle");
    let app = App::open(&dir).unwrap();
    let mut bytes = b"FNB1\x01\x00\x05\x00\x02\x00\x00\x00a.txt".to_vec();
    bytes.extend(b"hi");
    let bundle = dir.join("Shared.fnb");
    fs::write(&bundle, &bytes).unwrap();
    let id = import::import(&app, &bundle).unwrap();
    assert_eq!(fs::read(app.store.attachment_dir(&id).join("a.txt")).unwrap(), b"hi");

    bytes.pop();
    assert!(import::parse(&bytes).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reminders_fire_once() {
    let reminders = Reminders::default();
    let now = SystemTime::now();
    reminders.add(now, "n-1", 60).unwrap();
    assert!(reminders.take_due(now + Duration::from_secs(3599)).is_empty());
    assert_eq!(reminders.take_due(now + Duration::from_secs(3600)), ["n-1"]);
    assert!(reminders.take_due(now + Duration::from_secs(7200)).is_empty());
}
