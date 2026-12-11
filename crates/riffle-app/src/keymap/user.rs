//! The user keymap file (09 "User keymap", REQ-KEY-15/16/19).
//!
//! Format: a JSON array of `{ "context": "<Context>" | null, "bindings":
//! { "<keystroke>": "<command>" | null } }`, with `//` line comments.

use super::{known_commands, Contexts, KeySeq, Keymap, Platform, Preset, SEND_COMMANDS};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A problem shown in the keymap banner. `line` is 1-based when known.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KeymapIssue {
    pub line: Option<usize>,
    pub message: String,
}

impl KeymapIssue {
    pub fn banner_text(&self) -> String {
        match self.line {
            Some(l) => format!("keymap.json line {l}: {}", self.message),
            None => format!("keymap.json: {}", self.message),
        }
    }
}

/// One parsed user entry.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UserEntry {
    pub context: String,
    pub keys: String,
    pub command: Option<String>,
    pub line: usize,
}

/// Remove `//` comments outside strings, keeping line structure.
pub fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.lines() {
        let mut in_str = false;
        let mut escaped = false;
        let mut cut = line.len();
        let bytes: Vec<char> = line.chars().collect();
        let mut byte_pos = 0;
        let mut i = 0;
        while i < bytes.len() {
            let c = bytes[i];
            if in_str {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    in_str = false;
                }
            } else if c == '"' {
                in_str = true;
            } else if c == '/' && bytes.get(i + 1) == Some(&'/') {
                cut = byte_pos;
                break;
            }
            byte_pos += c.len_utf8();
            i += 1;
        }
        out.push_str(&line[..cut]);
        out.push('\n');
    }
    out
}

/// Parse the file. A syntax error is returned as an `Err` naming its line;
/// unknown contexts or commands and Send without a modifier are returned as
/// issues alongside the entries that did parse (09: "the rest of the file applies").
pub fn parse(src: &str) -> Result<(Vec<UserEntry>, Vec<KeymapIssue>), KeymapIssue> {
    let clean = strip_comments(src);
    let value: serde_json::Value = serde_json::from_str(&clean)
        .map_err(|e| KeymapIssue { line: Some(e.line()), message: format!("invalid JSON: {e}") })?;
    let arr = value
        .as_array()
        .ok_or(KeymapIssue { line: Some(1), message: "the file must be a JSON array".into() })?;
    let mut entries = Vec::new();
    let mut issues = Vec::new();
    for block in arr {
        let ctx = match block.get("context") {
            None | Some(serde_json::Value::Null) => "Global".to_string(),
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(_) => {
                issues.push(KeymapIssue { line: None, message: "context must be a string or null".into() });
                continue;
            }
        };
        let Some(bindings) = block.get("bindings").and_then(|b| b.as_object()) else {
            issues.push(KeymapIssue { line: None, message: format!("block for {ctx} has no bindings object") });
            continue;
        };
        for (keys, cmd) in bindings {
            let line = line_of(&clean, keys);
            let command = match cmd {
                serde_json::Value::Null => None,
                serde_json::Value::String(s) => Some(s.clone()),
                _ => {
                    issues.push(KeymapIssue { line: Some(line), message: format!("{keys:?}: command must be a string or null") });
                    continue;
                }
            };
            entries.push(UserEntry { context: ctx.clone(), keys: keys.clone(), command, line });
        }
    }
    Ok((entries, issues))
}

fn line_of(src: &str, key: &str) -> usize {
    let needle = format!("\"{key}\"");
    src.lines().position(|l| l.contains(&needle)).map(|i| i + 1).unwrap_or(1)
}

/// Apply user entries over a preset keymap. Returns the issues to show.
pub fn apply(keymap: &mut Keymap, entries: &[UserEntry]) -> Vec<KeymapIssue> {
    let mut issues = Vec::new();
    for e in entries {
        if !Contexts::get().exists(&e.context) {
            issues.push(KeymapIssue { line: Some(e.line), message: format!("unknown context {:?}; entry skipped", e.context) });
            continue;
        }
        let keys = match KeySeq::parse(&e.keys) {
            Ok(k) => k,
            Err(err) => {
                issues.push(KeymapIssue { line: Some(e.line), message: format!("bad keystroke {:?}: {err}", e.keys) });
                continue;
            }
        };
        match &e.command {
            None => keymap.unbind(&e.context, &keys),
            Some(cmd) => {
                if !known_commands().contains(cmd) {
                    issues.push(KeymapIssue { line: Some(e.line), message: format!("unknown command {cmd:?}; entry skipped") });
                    continue;
                }
                if SEND_COMMANDS.contains(&cmd.as_str()) && !keys.0.iter().all(|s| s.cmd || s.ctrl) {
                    issues.push(KeymapIssue {
                        line: Some(e.line),
                        message: format!("{} requires a modifier (Cmd or Ctrl); {:?} ignored", send_title(cmd), e.keys),
                    });
                    continue;
                }
                keymap.bind(&e.context, keys, cmd);
            }
        }
    }
    issues
}

fn send_title(cmd: &str) -> &'static str {
    match cmd {
        "riffle.send_and_done" => "Send and Done",
        "riffle.send_later" => "Send Later",
        _ => "Send",
    }
}

/// Build the effective keymap from a preset and the file's text.
/// `Err` means the file is unparseable and the caller keeps its previous keymap.
pub fn build(platform: Platform, preset: Preset, src: Option<&str>) -> Result<(Keymap, Vec<KeymapIssue>), KeymapIssue> {
    let mut km = Keymap::defaults(platform, preset);
    let Some(src) = src else { return Ok((km, vec![])) };
    if src.trim().is_empty() {
        return Ok((km, vec![]));
    }
    let (entries, mut issues) = parse(src)?;
    issues.extend(apply(&mut km, &entries));
    Ok((km, issues))
}

/// The platform path of `keymap.json` (09 "User keymap").
pub fn default_path() -> PathBuf {
    crate::settings::support_dir().join("keymap.json")
}

/// Watches `keymap.json` and rebuilds the keymap when it changes (REQ-KEY-16).
/// The app polls it every 250 ms, so a save applies within one second.
pub struct KeymapFile {
    pub path: PathBuf,
    pub platform: Platform,
    pub preset: Preset,
    last_seen: Option<(SystemTime, u64)>,
    pub keymap: Keymap,
    /// The banner, if the last load had problems.
    pub issues: Vec<KeymapIssue>,
}

impl KeymapFile {
    pub fn new(path: impl AsRef<Path>, platform: Platform, preset: Preset) -> KeymapFile {
        let mut f = KeymapFile {
            path: path.as_ref().to_path_buf(),
            platform,
            preset,
            last_seen: None,
            keymap: Keymap::defaults(platform, preset),
            issues: vec![],
        };
        f.reload();
        f
    }

    fn stamp(&self) -> Option<(SystemTime, u64)> {
        let m = std::fs::metadata(&self.path).ok()?;
        Some((m.modified().ok()?, m.len()))
    }

    /// Reload if the file changed since the last look. Returns true if the
    /// keymap or the banner changed.
    pub fn poll(&mut self) -> bool {
        let stamp = self.stamp();
        if stamp == self.last_seen {
            return false;
        }
        self.reload();
        true
    }

    pub fn reload(&mut self) {
        self.last_seen = self.stamp();
        let src = std::fs::read_to_string(&self.path).ok();
        match build(self.platform, self.preset, src.as_deref()) {
            Ok((km, issues)) => {
                self.keymap = km;
                self.issues = issues;
            }
            Err(issue) => {
                // Keep the previous keymap in force.
                self.issues = vec![issue];
            }
        }
    }

    pub fn set_preset(&mut self, preset: Preset) {
        self.preset = preset;
        self.reload();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_line_comments_but_not_inside_strings() {
        let s = strip_comments("[ // c\n {\"a\": \"x//y\"} ]");
        assert!(s.contains("x//y"));
        assert!(!s.contains("// c"));
    }
}
