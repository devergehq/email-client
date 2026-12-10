//! `settings.json` on disk: every change is written at once (REQ-SET-02),
//! and edits made outside Riffle are picked up live; an invalid file shows a
//! banner naming its line and keeps the last valid settings (REQ-SET-04).

use super::Settings;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// How often the window polls the file for outside edits.
pub const POLL_MS: u64 = 250;

pub struct SettingsStore {
    dir: PathBuf,
    /// What Riffle last wrote or read, so its own writes are not "outside edits"
    /// and a change the shell made directly is noticed.
    saved: Settings,
    saved_text: Option<String>,
    mtime: Option<SystemTime>,
    /// "settings.json line 12: …" while the file on disk is invalid.
    pub banner: Option<String>,
}

/// What [`SettingsStore::sync`] did.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SyncOutcome {
    /// The model changed and was written to disk.
    pub wrote: bool,
    /// An outside edit was applied to the model.
    pub reloaded: bool,
}

impl SettingsStore {
    /// Open the store in `dir` and load the settings it holds.
    pub fn open(dir: impl AsRef<Path>) -> (SettingsStore, Settings) {
        let mut st = SettingsStore { dir: dir.as_ref().to_path_buf(), saved: Settings::default(), saved_text: None, mtime: None, banner: None };
        let mut s = Settings::default();
        st.reload(&mut s);
        (st, s)
    }

    /// A store for settings already loaded (the shell loads them at launch).
    pub fn attach(dir: impl AsRef<Path>, current: &Settings) -> SettingsStore {
        let dir = dir.as_ref().to_path_buf();
        let path = Settings::path_in(&dir);
        let text = std::fs::read_to_string(&path).ok();
        let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        SettingsStore { dir, saved: current.clone(), saved_text: text, mtime, banner: None }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn path(&self) -> PathBuf {
        Settings::path_in(&self.dir)
    }

    /// Write `s` now (instant apply).
    pub fn save(&mut self, s: &Settings) -> std::io::Result<()> {
        s.save(&self.dir)?;
        self.saved = s.clone();
        self.saved_text = Some(s.to_json());
        self.mtime = std::fs::metadata(self.path()).and_then(|m| m.modified()).ok();
        self.banner = None;
        Ok(())
    }

    /// Set one key and write the file.
    pub fn set(&mut self, s: &mut Settings, key: &str, value: serde_json::Value, now_ms: i64) -> Result<(), String> {
        let value = super::schema::control(key).map(|c| c.clamp(value.clone())).unwrap_or(value);
        s.set(key, value)?;
        s.tick(now_ms);
        self.save(s).map_err(|e| e.to_string())
    }

    /// Read the file into `s` if it is valid; otherwise keep `s` and set the banner.
    /// Returns true when `s` changed.
    pub fn reload(&mut self, s: &mut Settings) -> bool {
        let path = self.path();
        self.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        let Ok(text) = std::fs::read_to_string(&path) else {
            // No file: defaults (first launch).
            self.saved_text = None;
            return false;
        };
        if self.saved_text.as_deref() == Some(text.as_str()) && self.banner.is_none() {
            return false;
        }
        self.saved_text = Some(text.clone());
        match Settings::parse(&text) {
            Ok(next) => {
                let next = next.normalised();
                self.banner = None;
                let changed = next != *s;
                *s = next.clone();
                self.saved = next;
                changed
            }
            Err(e) => {
                self.banner = Some(banner_text(&e));
                false
            }
        }
    }

    /// Called on a timer: write a change the shell made to the model (a View
    /// menu density change, say), then apply any outside edit of the file.
    pub fn sync(&mut self, s: &mut Settings, now_ms: i64) -> SyncOutcome {
        let mut out = SyncOutcome::default();
        // Never overwrite a hand edit that is still invalid: the banner asks the person to fix it.
        if (s.tick(now_ms) || *s != self.saved) && self.banner.is_none() {
            out.wrote = self.save(s).is_ok();
        }
        let mtime = std::fs::metadata(self.path()).and_then(|m| m.modified()).ok();
        if mtime != self.mtime {
            out.reloaded = self.reload(s);
        } else if mtime.is_some() {
            // Same mtime granularity can hide a fast second write: compare contents.
            if let Ok(text) = std::fs::read_to_string(self.path()) {
                if self.saved_text.as_deref() != Some(text.as_str()) {
                    out.reloaded = self.reload(s);
                }
            }
        }
        out
    }
}

/// "settings.json line 12: trailing comma", from a parse error.
pub fn banner_text(e: &serde_json::Error) -> String {
    let full = e.to_string();
    let msg = match full.rfind(" at line ") {
        Some(i) => &full[..i],
        None => &full,
    };
    format!("settings.json line {}: {msg}", e.line())
}
