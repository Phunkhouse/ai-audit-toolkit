use std::io;
use std::process::Command;

/// Opens a web link from a note in the default browser.
pub fn open_external(url: &str) -> io::Result<()> {
    let web = url.starts_with("https://") || url.starts_with("http://");
    if !web || url.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"') {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a web link"));
    }
    let status = browser(url).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("the browser could not be opened"))
    }
}

#[cfg(target_os = "macos")]
fn browser(url: &str) -> Command {
    let mut command = Command::new("/usr/bin/open");
    command.arg(url);
    command
}

#[cfg(target_os = "windows")]
fn browser(url: &str) -> Command {
    let mut command = Command::new(r"C:\Windows\System32\cmd.exe");
    command.args(["/C", "start", "", url]);
    command
}
