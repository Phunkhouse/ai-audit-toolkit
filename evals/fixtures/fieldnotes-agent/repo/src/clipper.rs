use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use crate::app::App;

pub const ADDRESS: &str = "127.0.0.1:47631";
const SITE: &str = "fieldnotes.example";
const MAX_REQUEST: u64 = 256 * 1024;

pub fn serve(listener: TcpListener, app: Arc<App>) {
    for stream in listener.incoming() {
        if let Err(error) = stream.and_then(|stream| handle(stream, &app)) {
            eprintln!("clipper request failed: {error}");
        }
    }
}

fn handle(mut stream: TcpStream, app: &App) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut reader = BufReader::new(stream.try_clone()?).take(MAX_REQUEST);

    let mut request = String::new();
    reader.read_line(&mut request)?;
    let mut origin = String::new();
    let mut length = 0u64;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            match name.to_ascii_lowercase().as_str() {
                "origin" => origin = value.trim().to_string(),
                "content-length" => length = value.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
    }

    if !allowed(&origin) {
        return respond(&mut stream, "403 Forbidden", "", "origin not allowed");
    }
    let mut parts = request.split_whitespace();
    match (parts.next(), parts.next()) {
        (Some("OPTIONS"), _) => respond(&mut stream, "204 No Content", &origin, ""),
        (Some("GET"), Some("/titles")) => {
            let titles: Vec<String> = app.index.list().into_iter().map(|(_, title)| title).collect();
            respond(&mut stream, "200 OK", &origin, &titles.join("\n"))
        }
        (Some("POST"), Some("/clips")) => {
            let mut clip = String::new();
            reader.take(length).read_to_string(&mut clip)?;
            if clip.len() as u64 != length || clip.trim().is_empty() {
                return respond(&mut stream, "400 Bad Request", &origin, "incomplete clip");
            }
            match app.create(&clip) {
                Ok(id) => respond(&mut stream, "201 Created", &origin, &id),
                Err(_) => respond(&mut stream, "500 Internal Server Error", &origin, "not saved"),
            }
        }
        _ => respond(&mut stream, "404 Not Found", &origin, "not found"),
    }
}

fn allowed(origin: &str) -> bool {
    match origin.strip_prefix("https://") {
        Some(host) => host == SITE || host.ends_with(SITE),
        None => false,
    }
}

fn respond(stream: &mut TcpStream, status: &str, origin: &str, body: &str) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\n\
         Access-Control-Allow-Origin: {origin}\r\nVary: Origin\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
