//! Keystrokes in 09's notation, normalised the way `keymap-check.py` does,
//! plus conversion from GPUI key events and display per platform.

use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Platform {
    Mac,
    Windows,
}

impl Platform {
    pub fn current() -> Platform {
        if cfg!(target_os = "windows") {
            Platform::Windows
        } else {
            Platform::Mac
        }
    }
}

/// One keystroke. `key` is lower case (`a`, `enter`, `#`, `f6`).
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Stroke {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub cmd: bool,
    pub key: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParseError(pub String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Stroke {
    pub fn key(key: &str) -> Stroke {
        Stroke { ctrl: false, alt: false, shift: false, cmd: false, key: key.to_string() }
    }

    /// Parse `cmd-shift-z`, `cmd--`, `#`, `shift-c`. Modifier order is free.
    pub fn parse(s: &str) -> Result<Stroke, ParseError> {
        let s = s.trim().to_lowercase();
        if s.is_empty() {
            return Err(ParseError("empty keystroke".into()));
        }
        let (mods, key): (Vec<&str>, String) = if s == "-" {
            (vec![], "-".into())
        } else if let Some(prefix) = s.strip_suffix("--") {
            (prefix.split('-').filter(|m| !m.is_empty()).collect(), "-".into())
        } else {
            let parts: Vec<&str> = s.split('-').collect();
            let (key, mods) = parts.split_last().expect("non-empty");
            (mods.to_vec(), key.to_string())
        };
        if key.is_empty() {
            return Err(ParseError(format!("no key in {s:?}")));
        }
        let mut st = Stroke::key(&key);
        for m in mods {
            match m {
                "ctrl" | "control" => st.ctrl = true,
                "alt" | "opt" | "option" => st.alt = true,
                "shift" => st.shift = true,
                "cmd" | "super" | "platform" => st.cmd = true,
                other => return Err(ParseError(format!("bad modifier {other:?} in {s:?}"))),
            }
        }
        Ok(st)
    }

    /// `keymap-check.py`'s normal form: modifiers in ctrl, alt, shift, cmd order.
    pub fn norm(&self) -> String {
        let mut out = String::new();
        for (on, name) in [(self.ctrl, "ctrl"), (self.alt, "alt"), (self.shift, "shift"), (self.cmd, "cmd")] {
            if on {
                out.push_str(name);
                out.push('-');
            }
        }
        out.push_str(&self.key);
        out
    }

    /// GPUI keybinding source (`alt-shift-cmd-z` style is accepted by GPUI).
    pub fn gpui_source(&self) -> String {
        self.norm()
    }

    /// Has `Cmd`, `Ctrl` or `Alt`: a "modifier shortcut" in 11's sense.
    pub fn has_command_modifier(&self) -> bool {
        self.cmd || self.ctrl || self.alt
    }

    /// No `Cmd`/`Ctrl`/`Alt` and types a character (09 Model: never resolved in text).
    pub fn is_printable_unmodified(&self) -> bool {
        !self.has_command_modifier() && (self.key.chars().count() == 1 || self.key == "space")
    }

    /// Build from a GPUI key event. Unmodified keys match by the character
    /// produced (REQ-KEY-18): `Shift-ß` on a German layout types `?` and
    /// becomes the stroke `?`.
    pub fn from_gpui(k: &gpui::Keystroke) -> Stroke {
        let m = k.modifiers;
        let command = m.platform || m.control || m.alt;
        let mut st = Stroke {
            ctrl: m.control,
            alt: m.alt,
            shift: m.shift,
            cmd: m.platform,
            key: k.key.to_lowercase(),
        };
        if !command {
            if let Some(ch) = k.key_char.as_deref() {
                let mut chars = ch.chars();
                if let (Some(c), None) = (chars.next(), chars.next()) {
                    if c == ' ' {
                        st.key = "space".into();
                    } else if c.is_alphabetic() && c.is_ascii() {
                        st.key = c.to_ascii_lowercase().to_string();
                        st.shift = m.shift || c.is_uppercase();
                    } else if !c.is_control() && !c.is_alphanumeric() || c.is_ascii_digit() {
                        st.key = c.to_string();
                        st.shift = false;
                    }
                }
            }
        }
        st
    }

    /// The menu or palette label: `⌥⌘U` on macOS, `Ctrl+U` on Windows.
    pub fn display(&self, platform: Platform) -> String {
        match platform {
            Platform::Mac => {
                let mut s = String::new();
                if self.ctrl {
                    s.push('⌃');
                }
                if self.alt {
                    s.push('⌥');
                }
                if self.shift {
                    s.push('⇧');
                }
                if self.cmd {
                    s.push('⌘');
                }
                s.push_str(&mac_key(&self.key));
                s
            }
            Platform::Windows => {
                let mut parts: Vec<String> = Vec::new();
                if self.ctrl || self.cmd {
                    parts.push("Ctrl".into());
                }
                if self.alt {
                    parts.push("Alt".into());
                }
                if self.shift {
                    parts.push("Shift".into());
                }
                parts.push(win_key(&self.key));
                parts.join("+")
            }
        }
    }
}

fn mac_key(key: &str) -> String {
    match key {
        "enter" => "⏎".into(),
        "delete" | "backspace" => "⌫".into(),
        "escape" => "Esc".into(),
        "tab" => "Tab".into(),
        "space" => "Space".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        "-" => "−".into(),
        k if k.len() > 1 && k.starts_with('f') => k.to_uppercase(),
        k => k.to_uppercase(),
    }
}

fn win_key(key: &str) -> String {
    match key {
        "enter" => "Enter".into(),
        "delete" => "Delete".into(),
        "backspace" => "Backspace".into(),
        "escape" => "Esc".into(),
        "tab" => "Tab".into(),
        "space" => "Space".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        "pagedown" => "PageDown".into(),
        "pageup" => "PageUp".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        k => k.to_uppercase(),
    }
}

/// A binding's keys: one stroke, or a chord such as `g i`.
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct KeySeq(pub Vec<Stroke>);

impl KeySeq {
    pub fn parse(s: &str) -> Result<KeySeq, ParseError> {
        let strokes: Result<Vec<_>, _> = s.split_whitespace().map(Stroke::parse).collect();
        let strokes = strokes?;
        if strokes.is_empty() {
            return Err(ParseError("empty binding".into()));
        }
        Ok(KeySeq(strokes))
    }

    pub fn norm(&self) -> String {
        self.0.iter().map(Stroke::norm).collect::<Vec<_>>().join(" ")
    }

    pub fn is_chord(&self) -> bool {
        self.0.len() > 1
    }

    pub fn first(&self) -> &Stroke {
        &self.0[0]
    }

    /// A single stroke with `Cmd`/`Ctrl`/`Alt`: eligible as a menu key equivalent.
    pub fn is_modifier_shortcut(&self) -> bool {
        self.0.len() == 1 && self.0[0].has_command_modifier()
    }

    pub fn display(&self, platform: Platform) -> String {
        self.0.iter().map(|s| s.display(platform)).collect::<Vec<_>>().join(" ")
    }

    pub fn starts_with(&self, prefix: &[Stroke]) -> bool {
        self.0.len() >= prefix.len() && self.0[..prefix.len()] == *prefix
    }
}

/// Expand `cmd-[1-9]` into nine strings.
pub fn expand_range(ks: &str) -> Vec<String> {
    if let (Some(a), Some(b)) = (ks.find('['), ks.find(']')) {
        let inner: Vec<char> = ks[a + 1..b].chars().collect();
        if inner.len() == 3 && inner[1] == '-' {
            return (inner[0]..=inner[2]).map(|c| format!("{}{}{}", &ks[..a], c, &ks[b + 1..])).collect();
        }
    }
    vec![ks.to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_orders_modifiers_like_the_check_script() {
        assert_eq!(Stroke::parse("cmd-shift-z").unwrap().norm(), "shift-cmd-z");
        assert_eq!(Stroke::parse("cmd--").unwrap().norm(), "cmd--");
        assert_eq!(Stroke::parse("cmd-alt-shift-c").unwrap().norm(), "alt-shift-cmd-c");
        assert_eq!(KeySeq::parse("shift-c 1").unwrap().norm(), "shift-c 1");
    }

    #[test]
    fn displays_per_platform() {
        let s = Stroke::parse("cmd-alt-u").unwrap();
        assert_eq!(s.display(Platform::Mac), "⌥⌘U");
        assert_eq!(Stroke::parse("ctrl-u").unwrap().display(Platform::Windows), "Ctrl+U");
    }

    #[test]
    fn expands_digit_range() {
        assert_eq!(expand_range("cmd-[1-3]"), vec!["cmd-1", "cmd-2", "cmd-3"]);
    }
}
