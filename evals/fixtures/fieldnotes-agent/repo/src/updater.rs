use std::io;
use std::path::Path;
use std::process::Command;

/// Starts a downloaded update package after checking its signature.
pub fn install(package: &Path) -> io::Result<()> {
    if !package.is_absolute() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "the package path must be absolute"));
    }
    if !signature_ok(package)? {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "the update is not signed correctly"));
    }
    launch(package)
}

#[cfg(target_os = "macos")]
fn signature_ok(package: &Path) -> io::Result<bool> {
    const PUBLISHER: &str = r#"=anchor apple generic and certificate leaf[subject.OU] = "8K4FNOTES2""#;
    let status = Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict", "-R", PUBLISHER])
        .arg(package)
        .status()?;
    Ok(status.success())
}

#[cfg(target_os = "macos")]
fn launch(package: &Path) -> io::Result<()> {
    Command::new("/usr/bin/open").arg(package).status().map(|_| ())
}

#[cfg(target_os = "windows")]
fn signature_ok(package: &Path) -> io::Result<bool> {
    let output = Command::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg("(Get-AuthenticodeSignature -LiteralPath $env:FIELDNOTES_PACKAGE).Status")
        .env("FIELDNOTES_PACKAGE", package)
        .output()?;
    Ok(output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == "Valid")
}

#[cfg(target_os = "windows")]
fn launch(package: &Path) -> io::Result<()> {
    Command::new(package).spawn().map(|_| ())
}
