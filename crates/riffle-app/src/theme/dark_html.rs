//! HTML mail in dark mode (13 "HTML mail in dark mode", REQ-APP-12/13).
//!
//! The heuristic runs on the sanitised HTML that riffle-render produces; it
//! only reads it, so it works with either rendering engine.

use super::{color::Rgba, AccentRole, Theme};
use std::collections::HashMap;

/// Settings › Appearance › HTML mail in dark mode (`appearance.dark_html`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum DarkHtmlSetting {
    #[default]
    Adapt,
    OriginalOnCard,
    AlwaysOriginal,
}

/// Which branch of mode 1 applies to a message.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdaptBranch {
    /// 1a: the message declares its own dark styles.
    DarkStyles,
    /// 1b: no colours set; render in theme colours.
    NoColours,
    /// 1c: anything else; render as mode 2.
    Fallback,
}

pub fn classify(html: &str) -> AdaptBranch {
    let l = html.to_lowercase();
    let squash: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    let dark_media = squash.contains("prefers-color-scheme:dark");
    let color_scheme_dark = (squash.contains("name=\"color-scheme\"") || squash.contains("color-scheme:")) && {
        let i = squash.find("color-scheme").unwrap_or(0);
        squash[i..].chars().take(80).collect::<String>().contains("dark")
    };
    if dark_media || color_scheme_dark {
        return AdaptBranch::DarkStyles;
    }
    if l.contains("bgcolor") || sets_background(&l) {
        return AdaptBranch::Fallback;
    }
    AdaptBranch::NoColours
}

/// Any `background`/`background-color` declaration on body, table or td
/// (inline style or a `<style>` rule).
fn sets_background(l: &str) -> bool {
    for tag in ["<body", "<table", "<td"] {
        let mut rest = l;
        while let Some(i) = rest.find(tag) {
            let end = rest[i..].find('>').map(|e| i + e).unwrap_or(rest.len());
            let open = &rest[i..end];
            if open.contains("style=") && (open.contains("background:") || open.contains("background-color")) {
                return true;
            }
            rest = &rest[end.min(rest.len())..];
            if rest.is_empty() {
                break;
            }
        }
    }
    if let Some(s) = l.find("<style") {
        let css = &l[s..l[s..].find("</style>").map(|e| s + e).unwrap_or(l.len())];
        for sel in ["body", "table", "td"] {
            let mut rest = css;
            while let Some(i) = rest.find(sel) {
                let block_end = rest[i..].find('}').map(|e| i + e).unwrap_or(rest.len());
                let block = &rest[i..block_end];
                if block.contains('{') && (block.contains("background:") || block.contains("background-color")) {
                    return true;
                }
                rest = &rest[block_end.min(rest.len())..];
                if rest.len() <= 1 {
                    break;
                }
                rest = &rest[1..];
            }
        }
    }
    false
}

/// How the reader should present one HTML message.
#[derive(Clone, PartialEq, Debug)]
pub enum Presentation {
    /// Render with the engine's dark scheme active (1a). The body colours the
    /// message's dark rules set, when they set them.
    OwnDarkScheme { background: Option<Rgba>, text: Option<Rgba> },
    /// Render with theme text on the theme window colour (1b); links in `accent.text`.
    ThemeColours { text: Rgba, background: Rgba, link: Rgba },
    /// Unchanged on a white paper card with 12 pt inset and 10 pt radius (mode 2).
    PaperCard { card: Rgba },
    /// Unchanged, full-bleed (mode 3).
    FullBleed,
    /// Light mode, or a plain-text message: no adaptation.
    Unchanged,
}

/// The per-message Original/Adapted toggle (REQ-RDR-14, REQ-APP-13).
#[derive(Clone, Debug, Default)]
pub struct OriginalToggles {
    original: HashMap<String, bool>,
}

impl OriginalToggles {
    pub fn toggle(&mut self, message_id: &str) {
        let e = self.original.entry(message_id.to_string()).or_insert(false);
        *e = !*e;
    }
    pub fn is_original(&self, message_id: &str) -> bool {
        self.original.get(message_id).copied().unwrap_or(false)
    }
}

pub fn present(theme: &Theme, setting: DarkHtmlSetting, html: Option<&str>, original: bool) -> Presentation {
    let Some(html) = html else { return Presentation::Unchanged };
    if !theme.dark() {
        return Presentation::Unchanged;
    }
    let original_mode = |s: DarkHtmlSetting| match s {
        DarkHtmlSetting::AlwaysOriginal => Presentation::FullBleed,
        _ => Presentation::PaperCard { card: theme.paper_card() },
    };
    if original || setting != DarkHtmlSetting::Adapt {
        return original_mode(setting);
    }
    match classify(html) {
        AdaptBranch::DarkStyles => {
            let (background, text) = dark_body_colours(html);
            Presentation::OwnDarkScheme { background, text }
        }
        AdaptBranch::NoColours => Presentation::ThemeColours {
            text: theme.c("text.primary"),
            background: theme.c("bg.window"),
            link: theme.accent(AccentRole::Link),
        },
        AdaptBranch::Fallback => Presentation::PaperCard { card: theme.paper_card() },
    }
}

fn parse_hex(v: &str) -> Option<Rgba> {
    let v = v.trim().trim_end_matches("!important").trim();
    let h = v.strip_prefix('#')?;
    let h: String = h.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    let n = match h.len() {
        6 => u32::from_str_radix(&h, 16).ok()?,
        3 => {
            let e: String = h.chars().flat_map(|c| [c, c]).collect();
            u32::from_str_radix(&e, 16).ok()?
        }
        _ => return None,
    };
    Some(Rgba::hex(n))
}

/// The `body` background and colour inside the message's dark media block.
pub fn dark_body_colours(html: &str) -> (Option<Rgba>, Option<Rgba>) {
    let l = html.to_lowercase();
    let Some(m) = l.find("prefers-color-scheme") else { return (None, None) };
    let rest = &l[m..];
    let Some(open) = rest.find('{') else { return (None, None) };
    let inner = &rest[open + 1..];
    let Some(b) = inner.find("body") else { return (None, None) };
    let after = &inner[b..];
    let (Some(o), Some(c)) = (after.find('{'), after.find('}')) else { return (None, None) };
    if c < o {
        return (None, None);
    }
    let decls = &after[o + 1..c];
    let mut bg = None;
    let mut fg = None;
    for d in decls.split(';') {
        let mut kv = d.splitn(2, ':');
        let (Some(k), Some(v)) = (kv.next(), kv.next()) else { continue };
        match k.trim() {
            "background" | "background-color" => bg = parse_hex(v),
            "color" => fg = parse_hex(v),
            _ => {}
        }
    }
    (bg, fg)
}
