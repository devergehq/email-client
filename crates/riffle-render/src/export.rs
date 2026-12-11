//! "Open in browser" (REQ-RDR-32; 04 "Open in browser"; REQ-SEC-07).
//!
//! Writes the sanitised HTML, with `riffle-blocked:` references left in place,
//! `cid:` images inlined as raster `data:` URLs, and a `default-src 'none'`
//! CSP as the first element of `<head>`, to the per-session `0700` directory.

use base64::Engine;
use std::collections::HashMap;
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The one-line warning shown before the first export of a session.
pub const BROWSER_WARNING: &str = "Links clicked in the browser skip Riffle's lookalike-link checks.";

/// The CSP placed first in `<head>`.
pub const CSP_META: &str = "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\">";

/// Per-session export state.
pub struct BrowserExport {
    dir: PathBuf,
    warned: bool,
    counter: u32,
}

/// Create (or tighten) the per-session directory to mode 0700.
pub fn ensure_session_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    owner_only_dir(dir)
}

#[cfg(unix)]
fn owner_only_dir(dir: &Path) -> io::Result<()> {
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
}

/// On Windows the per-user profile directory already restricts access to the user (14).
#[cfg(not(unix))]
fn owner_only_dir(_dir: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn read_only_file(path: &Path) -> io::Result<()> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o400))
}

#[cfg(not(unix))]
fn read_only_file(path: &Path) -> io::Result<()> {
    let mut p = fs::metadata(path)?.permissions();
    p.set_readonly(true);
    fs::set_permissions(path, p)
}

/// Delete every export: on quit, and again at the next launch (catches a crash).
pub fn wipe_session_dir(dir: &Path) -> io::Result<()> {
    match fs::remove_dir_all(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

fn mime_of(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, ..] => Some("image/jpeg"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

/// The exported document.
pub fn export_html(sanitized_html: &str, cids: &HashMap<String, Vec<u8>>) -> String {
    let mut body = sanitized_html.to_string();
    for (cid, bytes) in cids {
        let enc: String = crate::css::rewrite_cid_key(cid);
        let needle = format!("riffle-cid:{enc}");
        let repl = match mime_of(bytes) {
            Some(m) => format!("data:{m};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)),
            None => "riffle-blocked:cid".into(),
        };
        body = body.replace(&needle, &repl);
    }
    format!("<!DOCTYPE html><html><head>{CSP_META}<meta charset=\"utf-8\"></head><body>{body}</body></html>")
}

impl BrowserExport {
    pub fn new(session_dir: PathBuf) -> Self {
        Self { dir: session_dir, warned: false, counter: 0 }
    }

    /// True until the warning has been shown once this session.
    pub fn needs_warning(&self) -> bool {
        !self.warned
    }

    /// The user chose Open on the warning.
    pub fn accept_warning(&mut self) {
        self.warned = true;
    }

    /// Write the export and return its path. Refuses before the warning is accepted.
    pub fn export(&mut self, sanitized_html: &str, cids: &HashMap<String, Vec<u8>>) -> io::Result<PathBuf> {
        if !self.warned {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, BROWSER_WARNING));
        }
        ensure_session_dir(&self.dir)?;
        self.counter += 1;
        let path = self.dir.join(format!("message-{}.html", self.counter));
        fs::write(&path, export_html(sanitized_html, cids))?;
        // The attribute needs write access, so it goes on before the file becomes read-only.
        crate::quarantine::mark(&path)?;
        read_only_file(&path)?;
        Ok(path)
    }
}
