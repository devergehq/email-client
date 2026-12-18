//! Design tokens: a mirror of 13's tables. Views read colours only through
//! [`super::Theme`]; this file is the one place hex values live (REQ-APP-01).

use super::color::Rgba;

/// A colour token with its Light and Dark values.
#[derive(Clone, Copy, Debug)]
pub struct ColorToken {
    pub name: &'static str,
    pub light: Rgba,
    pub dark: Rgba,
}

const fn t(name: &'static str, light: u32, dark: u32) -> ColorToken {
    ColorToken { name, light: Rgba::hex(light), dark: Rgba::hex(dark) }
}

/// Surfaces, borders and foregrounds that do not depend on the accent.
pub const STATIC_TOKENS: &[ColorToken] = &[
    t("bg.window", 0xFFFFFF, 0x1C1C1E),
    t("bg.sidebar", 0xF5F5F7, 0x151517),
    t("bg.toolbar", 0xFFFFFF, 0x1C1C1E),
    t("bg.raised", 0xFFFFFF, 0x242427),
    t("bg.row.hover", 0xF2F2F5, 0x232326),
    t("bg.row.selected.inactive", 0xECECEF, 0x2A2A2D),
    t("bg.critical.tint", 0xFDECEA, 0x3A1F1E),
    t("bg.warning.tint", 0xFDF3E1, 0x33291A),
    t("bg.agent.tint", 0xF3F1FA, 0x24222C),
    t("bg.badge", 0xEDEDF0, 0x2E2E32),
    t("border.subtle", 0xE5E5EA, 0x2C2C2F),
    t("border.strong", 0x86868C, 0x77777E),
    // The metadata panel's pass badges (D134).
    t("border.success", 0xBFE5CF, 0x24563A),
    t("danger.fill", 0xC0291D, 0xC4352A),
    t("text.primary", 0x1D1D1F, 0xF2F2F4),
    t("text.secondary", 0x5F5F66, 0xA8A8AF),
    // A read sender in the list: one step down from primary, as the design draws it (D133).
    t("text.sender.read", 0x3A3A3F, 0xD4D4D9),
    t("text.tertiary", 0x66666C, 0x9E9EA5),
    // Text being written in a composer: the design's $body, a step softer than primary (D163).
    t("text.body", 0x2A2A2E, 0xE4E4E8),
    t("accent.on", 0xFFFFFF, 0xFFFFFF),
    t("critical.text", 0xB42318, 0xFF8A80),
    t("warning.text", 0x8A4B00, 0xF2B45A),
    t("success.text", 0x17693A, 0x6CCB8F),
    t("danger.on", 0xFFFFFF, 0xFFFFFF),
    t("critical.bar", 0xB42318, 0xFF8A80),
];

/// `bg.overlay.scrim`: black at 24 % (light) and 48 % (dark).
pub const SCRIM_LIGHT: Rgba = Rgba::hex(0x000000).with_alpha(61);
pub const SCRIM_DARK: Rgba = Rgba::hex(0x000000).with_alpha(122);

/// White paper card for original-colour HTML mail (13, mode 2).
pub const PAPER_CARD: Rgba = Rgba::hex(0xFFFFFF);

/// Tokens that come from the accent set.
pub const ACCENT_TOKENS: &[&str] = &["bg.row.selected", "bg.row.unread", "accent.fill", "accent.text", "focus.ring", "unread.dot"];

/// One accent set (13 "Accent").
#[derive(Clone, Copy, Debug)]
pub struct AccentSet {
    pub name: &'static str,
    pub light_fill: Rgba,
    pub light_selected: Rgba,
    pub dark_fill: Rgba,
    pub dark_text: Rgba,
    pub dark_selected: Rgba,
}

const fn a(name: &'static str, lf: u32, ls: u32, df: u32, dt: u32, ds: u32) -> AccentSet {
    AccentSet {
        name,
        light_fill: Rgba::hex(lf),
        light_selected: Rgba::hex(ls),
        dark_fill: Rgba::hex(df),
        dark_text: Rgba::hex(dt),
        dark_selected: Rgba::hex(ds),
    }
}

pub const ACCENT_SETS: [AccentSet; 8] = [
    a("Fini Blue", 0x1F5FD6, 0xE4ECFA, 0x2F64D0, 0x7EA6F8, 0x223253),
    a("Indigo", 0x4F46E5, 0xEAE9FC, 0x5B54E0, 0xA5A1FA, 0x2F2D58),
    a("Purple", 0x7E3BD0, 0xF0E7F9, 0x7E44C9, 0xC3A1F5, 0x392851),
    a("Pink", 0xB8246F, 0xF6E5EE, 0xB03272, 0xF28DC0, 0x482337),
    a("Teal", 0x0B7471, 0xE2EEEE, 0x11706D, 0x4FC9C2, 0x193536),
    a("Green", 0x1D7A3A, 0xE4EFE7, 0x217038, 0x6BCB86, 0x1E3526),
    a("Sky", 0x0369A1, 0xE1EDF4, 0x0A6699, 0x6CC0EE, 0x173243),
    a("Graphite", 0x5B5B63, 0xEBEBEC, 0x5E5E66, 0xB4B4BC, 0x303034),
];

/// Account colours in auto-assign order (13 "Account colours").
#[derive(Clone, Copy, Debug)]
pub struct AccountColor {
    pub name: &'static str,
    pub light: Rgba,
    pub dark: Rgba,
}

const fn ac(name: &'static str, light: u32, dark: u32) -> AccountColor {
    AccountColor { name, light: Rgba::hex(light), dark: Rgba::hex(dark) }
}

pub const ACCOUNT_COLORS: [AccountColor; 8] = [
    // The design frames' three account colours first (D130).
    ac("Teal", 0x0F766E, 0x2DD4BF),
    ac("Orange", 0xC2410C, 0xFB923C),
    ac("Blue", 0x2563EB, 0x6B9BFF),
    ac("Forest", 0x1F5130, 0x33945C),
    ac("Mauve", 0x7A5C7F, 0xB99AB0),
    ac("Olive", 0x5E8A12, 0x8DB33A),
    ac("Umber", 0x62410E, 0xA07850),
    ac("Mustard", 0x8A7A00, 0xE0D060),
];

/// Composite tokens: name → (foreground tokens, background token).
pub const COMPOSITES: &[(&str, &[&str], &str)] = &[
    ("chip.critical", &["critical.text"], "bg.critical.tint"),
    ("banner.critical", &["text.primary", "critical.text"], "bg.critical.tint"),
    ("banner.warning", &["text.primary", "warning.text"], "bg.warning.tint"),
    ("marker.possibly_critical", &["warning.text"], "bg.warning.tint"),
    ("marker.new_sender", &["text.secondary"], "bg.badge"),
    ("button.destructive", &["danger.on"], "danger.fill"),
    ("summary.block", &["text.primary", "text.secondary"], "bg.agent.tint"),
];

/// 13's usage matrix: (foreground, surfaces, threshold). The surfaces are the
/// columns marked with a ratio in either theme.
pub const USAGE_MATRIX: &[(&str, &[&str], f64)] = &[
    (
        "text.primary",
        &["bg.window", "bg.sidebar", "bg.raised", "bg.row.hover", "bg.row.selected", "bg.row.selected.inactive", "bg.row.unread", "bg.critical.tint", "bg.warning.tint", "bg.agent.tint"],
        4.5,
    ),
    (
        "text.secondary",
        &["bg.window", "bg.sidebar", "bg.raised", "bg.row.hover", "bg.row.selected", "bg.row.selected.inactive", "bg.row.unread", "bg.critical.tint", "bg.warning.tint", "bg.agent.tint"],
        4.5,
    ),
    ("text.tertiary", &["bg.window", "bg.sidebar", "bg.raised", "bg.row.hover", "bg.row.selected", "bg.row.selected.inactive", "bg.row.unread", "bg.agent.tint"], 4.5),
    ("accent.text", &["bg.window", "bg.sidebar", "bg.raised"], 4.5),
    ("critical.text", &["bg.window", "bg.sidebar", "bg.row.hover", "bg.row.selected", "bg.row.selected.inactive", "bg.critical.tint"], 4.5),
    ("warning.text", &["bg.window", "bg.row.hover", "bg.row.selected", "bg.row.selected.inactive", "bg.warning.tint"], 4.5),
    ("success.text", &["bg.window", "bg.sidebar"], 4.5),
    ("critical.bar", &["bg.window", "bg.row.hover", "bg.row.selected", "bg.row.selected.inactive"], 3.0),
    ("unread.dot", &["bg.window", "bg.row.hover", "bg.row.selected", "bg.row.selected.inactive", "bg.row.unread"], 3.0),
    ("focus.ring", &["bg.window", "bg.sidebar", "bg.raised", "bg.row.selected"], 3.0),
    ("border.strong", &["bg.window", "bg.sidebar", "bg.raised"], 3.0),
];

/// Pairs drawn on their own fill.
pub const OWN_FILL_PAIRS: &[(&str, &str, f64)] =
    &[("accent.on", "accent.fill", 4.5), ("danger.on", "danger.fill", 4.5), ("text.secondary", "bg.badge", 4.5)];

/// Surfaces an account marker is drawn on (REQ-APP-04).
pub const ACCOUNT_MARKER_SURFACES: &[&str] =
    &["bg.window", "bg.sidebar", "bg.raised", "bg.row.hover", "bg.row.selected", "bg.row.selected.inactive", "bg.row.unread"];

/// Every token name in this file (for the design-frame diff, REQ-APP-16).
pub fn all_token_names() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = STATIC_TOKENS.iter().map(|t| t.name).collect();
    v.extend_from_slice(ACCENT_TOKENS);
    v.push("bg.overlay.scrim");
    v.sort();
    v.dedup();
    v
}
