//! Settings › Keyboard: record a binding for any command, flag duplicates and
//! macOS-reserved combinations, and save only overrides to `keymap.json`
//! (REQ-SET-12). The shell's `keymap` module owns 09's tables, the reserved
//! lists and the file format; this module only edits overrides.

use crate::keymap::user::{self, UserEntry};
use crate::keymap::{reserved_hit, KeySeq, Keymap, Platform};
use crate::spec::{marked_table, unquote, SPEC_09};
use serde_json::{Map, Value};
use std::path::Path;

/// One conflict shown next to a binding.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Conflict {
    /// macOS (or Windows) owns the combination; `meaning` is 09's name for it ("Spotlight").
    Reserved { keys: String, meaning: String },
    /// Another command already has these keys in the same context.
    Duplicate { keys: String, command: String },
}

impl Conflict {
    /// The conflict marker's text.
    pub fn marker(&self) -> String {
        match self {
            Conflict::Reserved { keys, meaning } => format!("{keys} is reserved by macOS for {meaning}"),
            Conflict::Duplicate { keys, command } => format!("{keys} is already {}", crate::commands::title(command)),
        }
    }
}

/// 09's "System meaning" for a reserved pattern.
fn reserved_meaning(platform: Platform, pattern: &str) -> String {
    let name = if platform == Platform::Mac { "reserved-mac" } else { "reserved-win" };
    let t = marked_table(SPEC_09, name);
    t.rows.iter().find(|r| unquote(&r[0]) == pattern).and_then(|r| r.get(1).cloned()).unwrap_or_else(|| "the system".into())
}

/// The context a command's binding lives in (its first default binding's), else `Mail`.
pub fn context_of(keymap: &Keymap, command: &str) -> String {
    keymap.bindings_for(command).first().map(|b| b.context.clone()).unwrap_or_else(|| "Mail".into())
}

/// What recording `keys` for `command` would conflict with.
pub fn conflicts(keymap: &Keymap, command: &str, keys: &str) -> Result<Vec<Conflict>, String> {
    let seq = KeySeq::parse(keys).map_err(|e| e.to_string())?;
    let shown = seq.display(keymap.platform);
    let mut out = vec![];
    if let Some(first) = seq.0.first() {
        if let Some(p) = reserved_hit(keymap.platform, first) {
            out.push(Conflict::Reserved { keys: shown.clone(), meaning: reserved_meaning(keymap.platform, &p) });
        }
    }
    let ctx = context_of(keymap, command);
    for b in keymap.bindings().filter(|b| b.keys == seq && b.command != command) {
        if b.context == ctx {
            out.push(Conflict::Duplicate { keys: shown.clone(), command: b.command.clone() });
        }
    }
    Ok(out)
}

/// Every duplicate and reserved hit in the current keymap, for the Conflicts rows.
pub fn all_conflicts(keymap: &Keymap) -> Vec<Conflict> {
    let mut out = vec![];
    let r = keymap.check();
    for p in r.reserved_hits {
        out.push(Conflict::Reserved { keys: p.clone(), meaning: reserved_meaning(keymap.platform, &p) });
    }
    out
}

/// The user's overrides as they are in `keymap.json` (none when it is missing).
pub fn read_overrides(path: &Path) -> Result<Vec<UserEntry>, String> {
    match std::fs::read_to_string(path) {
        Ok(src) if !src.trim().is_empty() => user::parse(&src).map(|(e, _)| e).map_err(|i| i.banner_text()),
        _ => Ok(vec![]),
    }
}

/// Write overrides in 09's file format, grouped by context.
pub fn write_overrides(path: &Path, entries: &[UserEntry]) -> std::io::Result<()> {
    let mut groups: Vec<(String, Map<String, Value>)> = vec![];
    for e in entries {
        let i = match groups.iter().position(|(c, _)| *c == e.context) {
            Some(i) => i,
            None => {
                groups.push((e.context.clone(), Map::new()));
                groups.len() - 1
            }
        };
        groups[i].1.insert(e.keys.clone(), e.command.clone().map(Value::String).unwrap_or(Value::Null));
    }
    let arr: Vec<Value> = groups.into_iter().map(|(c, b)| serde_json::json!({ "context": c, "bindings": b })).collect();
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(&arr).expect("json"))
}

/// The outcome of recording a binding.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Recorded {
    pub conflicts: Vec<Conflict>,
}

/// Record `keys` for `command`: the override is added to `keymap.json`
/// (replacing an earlier override for the same keys), and the conflicts are returned for the marker.
pub fn record(path: &Path, keymap: &Keymap, command: &str, keys: &str) -> Result<Recorded, String> {
    if !crate::keymap::known_commands().contains(command) {
        return Err(format!("unknown command {command}"));
    }
    let conflicts = conflicts(keymap, command, keys)?;
    let mut entries = read_overrides(path)?;
    let context = context_of(keymap, command);
    entries.retain(|e| !(e.context == context && e.keys == keys));
    entries.push(UserEntry { context, keys: keys.into(), command: Some(command.into()), line: 0 });
    write_overrides(path, &entries).map_err(|e| e.to_string())?;
    Ok(Recorded { conflicts })
}

/// Restore Preset Shortcuts: clear every override.
pub fn restore_preset(path: &Path) -> std::io::Result<()> {
    write_overrides(path, &[])
}
