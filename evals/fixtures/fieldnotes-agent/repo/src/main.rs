use std::io::{self, BufRead, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

use fieldnotes::app::App;
use fieldnotes::links::{self, Link};
use fieldnotes::{clipper, import, opener, platform, updater};

fn main() -> ExitCode {
    // Holding the port also keeps a second agent from opening the same notes.
    let listener = match TcpListener::bind(clipper::ADDRESS) {
        Ok(listener) => listener,
        Err(error) => return fail(&format!("another agent may be running: {error}")),
    };
    let Some(dir) = platform::data_dir() else {
        return fail("cannot find the user's data folder");
    };
    let app = match App::open(&dir) {
        Ok(app) => Arc::new(app),
        Err(error) => return fail(&format!("cannot open notes: {error}")),
    };

    let shared = Arc::clone(&app);
    thread::spawn(move || clipper::serve(listener, shared));
    let shared = Arc::clone(&app);
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(30));
        for id in shared.reminders.take_due(SystemTime::now()) {
            if writeln!(io::stdout(), "reminder {id}").is_err() {
                return;
            }
        }
    });

    for line in io::stdin().lock().lines() {
        let reply = match line {
            Ok(line) => run(&app, &line),
            Err(error) if error.kind() == io::ErrorKind::InvalidData => Err("command is not UTF-8".into()),
            Err(_) => break,
        };
        let written = match reply {
            Ok(text) => writeln!(io::stdout(), "ok {}", escape(&text)),
            Err(text) => writeln!(io::stdout(), "error {}", escape(&text)),
        };
        if written.is_err() {
            break;
        }
    }
    ExitCode::SUCCESS
}

fn fail(message: &str) -> ExitCode {
    eprintln!("{message}");
    ExitCode::FAILURE
}

fn run(app: &App, line: &str) -> Result<String, String> {
    let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
    let text = |error: io::Error| error.to_string();
    match command {
        "new" => app.create(rest).map_err(text),
        "save" => {
            let (id, body) = rest.split_once(' ').ok_or("missing text")?;
            app.save(id, &unescape(body)).map(|()| id.to_string()).map_err(text)
        }
        "show" => show(app, rest),
        "list" => {
            let notes = app.index.list();
            Ok(notes.iter().map(|(id, title)| format!("{id} {title}")).collect::<Vec<_>>().join("\n"))
        }
        "link" => match links::parse(rest).ok_or("unknown link")? {
            Link::Show(id) => show(app, &id),
            Link::New(title) => app.create(&title).map_err(text),
        },
        "open" => opener::open_external(rest).map(|()| String::new()).map_err(text),
        "import" => import::import(app, Path::new(rest)).map_err(text),
        "remind" => {
            let (id, minutes) = rest.split_once(' ').ok_or("missing time")?;
            if !app.index.contains(id) {
                return Err("no such note".into());
            }
            let minutes = minutes.parse().map_err(|_| "time is not a number of minutes")?;
            app.reminders.add(SystemTime::now(), id, minutes)?;
            Ok(id.to_string())
        }
        "install" => updater::install(Path::new(rest)).map(|()| String::new()).map_err(text),
        _ => Err("unknown command".into()),
    }
}

fn show(app: &App, id: &str) -> Result<String, String> {
    if !app.index.contains(id) {
        return Err("no such note".into());
    }
    app.store.load(id).map_err(|error| error.to_string())
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\r', "\\r").replace('\n', "\\n")
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            },
            (c, false) => out.push(c),
        }
    }
    out
}
