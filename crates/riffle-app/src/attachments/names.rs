//! File names (06 "File names", REQ-ATT-15) and the ` (2)` collision rule
//! (REQ-ATT-08, REQ-ATT-28).

use std::path::{Path, PathBuf};

const BIDI: [char; 12] = ['\u{202A}', '\u{202B}', '\u{202C}', '\u{202D}', '\u{202E}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{200E}', '\u{200F}', '\u{061C}'];
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];
pub const MAX_BYTES: usize = 255;

/// A declared name made safe to write: no separators, no `..`, no control or
/// bidirectional characters, no leading dots, at most 255 bytes, and no
/// Windows-reserved device name.
pub fn sanitise(declared: &str) -> String {
    let mut s: String = declared
        .chars()
        .filter(|c| !c.is_control() && !BIDI.contains(c))
        .map(|c| if matches!(c, '/' | '\\' | ':') { '_' } else { c })
        .collect();
    while s.contains("..") {
        s = s.replace("..", "");
    }
    let s = s.trim_matches(|c: char| c == '_' || c.is_whitespace());
    let s = s.trim_start_matches('.');
    let mut s = s.to_string();
    if s.is_empty() {
        s = "attachment".into();
    }
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    if RESERVED.contains(&stem.as_str()) {
        s = format!("_{s}");
    }
    if s.len() > MAX_BYTES {
        let ext = s.rsplit_once('.').map(|(_, e)| format!(".{e}")).filter(|e| e.len() < 16).unwrap_or_default();
        let mut cut = MAX_BYTES - ext.len();
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        s = format!("{}{ext}", &s[..cut]);
    }
    s
}

/// `dir/name`, or `name (2)`, `name (3)` … when taken. Never an existing path.
pub fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if !p.exists() {
        return p;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.to_string(), String::new()),
    };
    (2..).map(|n| dir.join(format!("{stem} ({n}){ext}"))).find(|p| !p.exists()).expect("a free name")
}
