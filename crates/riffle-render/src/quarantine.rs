//! `com.apple.quarantine` on files Riffle writes outside its cache (REQ-ATT-10, REQ-RDR-33).

use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const QUARANTINE_ATTR: &str = "com.apple.quarantine";

/// The attribute value: flags;hex time;agent name;event id.
pub fn value() -> String {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut id = [0u8; 16];
    getrandom::fill(&mut id).ok();
    let hex: String = id.iter().map(|b| format!("{b:02X}")).collect();
    format!("0083;{t:08x};Riffle;{}-{}-{}-{}-{}", &hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..])
}

#[cfg(unix)]
pub fn mark(path: &Path) -> io::Result<()> {
    xattr::set(path, QUARANTINE_ATTR, value().as_bytes())
}

/// Windows marks downloads with the Mark of the Web, owned by riffle-platform (06); no xattr here.
#[cfg(not(unix))]
pub fn mark(_path: &Path) -> io::Result<()> {
    Ok(())
}
