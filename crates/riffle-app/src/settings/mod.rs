//! Settings (12, SET): a stub for the settings worker.
//!
//! The shell needs a handful of values (theme, accent, density, text size,
//! keyboard preset, footer visibility) and a place to persist them. The
//! settings worker owns the Settings window and every other key; add fields
//! here, and panes under `views/settings/`.

use crate::keymap::Preset;
use crate::theme::{dark_html::DarkHtmlSetting, AccentChoice, Density, ThemeMode};
use std::path::{Path, PathBuf};

/// `~/Library/Application Support/Riffle` (macOS) or `%APPDATA%\Riffle`.
/// `RIFFLE_SUPPORT_DIR` overrides it (tests, multiple profiles).
pub fn support_dir() -> PathBuf {
    if let Ok(d) = std::env::var("RIFFLE_SUPPORT_DIR") {
        return PathBuf::from(d);
    }
    if cfg!(target_os = "windows") {
        if let Ok(a) = std::env::var("APPDATA") {
            return PathBuf::from(a).join("Riffle");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Library/Application Support/Riffle")
}

#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeMode,
    pub accent: AccentChoice,
    pub density: Density,
    pub font_size: f32,
    pub dark_html: DarkHtmlSetting,
    /// `keyboard.preset`: "riffle" or "superhuman".
    pub keyboard_preset: String,
    /// `view.footer`
    pub footer: bool,
    /// `undo.toast_seconds`
    pub undo_toast_seconds: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: ThemeMode::System,
            accent: AccentChoice::default(),
            density: Density::Comfortable,
            font_size: 13.0,
            dark_html: DarkHtmlSetting::Adapt,
            keyboard_preset: "riffle".into(),
            footer: true,
            undo_toast_seconds: 5,
        }
    }
}

impl Settings {
    pub fn preset(&self) -> Preset {
        if self.keyboard_preset == "superhuman" { Preset::Superhuman } else { Preset::Riffle }
    }

    pub fn path_in(dir: &Path) -> PathBuf {
        dir.join("settings.json")
    }

    pub fn load(dir: &Path) -> Settings {
        std::fs::read_to_string(Self::path_in(dir)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        std::fs::write(Self::path_in(dir), serde_json::to_string_pretty(self).expect("settings serialise"))
    }
}

/// The settings area (SET). Owned by the settings worker; the shell only
/// keeps `support_dir` and the fields above that it reads.
#[derive(Default)]
pub struct SettingsArea {}

impl crate::areas::Area for SettingsArea {
    fn name(&self) -> &'static str {
        "settings"
    }
}
