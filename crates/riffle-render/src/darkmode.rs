//! Dark mode for HTML mail: three cases, no inverter (REQ-RDR-13, REQ-RDR-14; 04 "Dark mode for HTML mail").

use crate::render::Scheme;
use crate::sanitize::ColourFacts;
use serde::{Deserialize, Serialize};

/// Which of the three cases a message falls in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DarkCase {
    /// Declares dark support: render with the dark scheme active.
    DeclaresDark,
    /// Sets no colours: render in Riffle's theme colours.
    NoColours,
    /// Designed with explicit colours: render unchanged on a light paper card.
    Designed,
}

pub fn classify(c: &ColourFacts) -> DarkCase {
    if c.declares_dark {
        DarkCase::DeclaresDark
    } else if !c.sets_colours {
        DarkCase::NoColours
    } else {
        DarkCase::Designed
    }
}

/// The per-message toggle, and the setting that chooses its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DarkToggle {
    /// The three-case rule: designed mail on a light card.
    #[default]
    Original,
    /// Designed mail also re-rendered in theme colours.
    Adapted,
}

/// Riffle's dark theme colours used for adaptation.
pub const THEME_BG: &str = "#1e1e1e";
pub const THEME_TEXT: &str = "#e6e6e6";
pub const THEME_LINK: &str = "#8ab4f8";

/// How to render one message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DarkPlan {
    pub case: DarkCase,
    pub toggle: DarkToggle,
    pub scheme: Scheme,
    pub theme_css: Option<String>,
    /// The GPUI card draws a light, rounded, inset paper surface behind the body.
    pub paper_card: bool,
}

fn theme_css(force: bool) -> String {
    if force {
        format!(
            "html,body{{background:{THEME_BG} !important}}*{{color:{THEME_TEXT} !important;background-color:transparent !important;background-image:none !important;border-color:#444 !important}}a,a *{{color:{THEME_LINK} !important}}"
        )
    } else {
        format!("html,body{{background:{THEME_BG};color:{THEME_TEXT}}}a{{color:{THEME_LINK}}}")
    }
}

/// Plan the rendering for the app's appearance.
pub fn plan(app_dark: bool, case: DarkCase, toggle: DarkToggle) -> DarkPlan {
    if !app_dark {
        return DarkPlan { case, toggle, scheme: Scheme::Light, theme_css: None, paper_card: false };
    }
    match (case, toggle) {
        (DarkCase::DeclaresDark, _) => DarkPlan { case, toggle, scheme: Scheme::Dark, theme_css: None, paper_card: false },
        (DarkCase::NoColours, _) => DarkPlan { case, toggle, scheme: Scheme::Dark, theme_css: Some(theme_css(false)), paper_card: false },
        (DarkCase::Designed, DarkToggle::Original) => DarkPlan {
            case,
            toggle,
            scheme: Scheme::Light,
            theme_css: Some("html,body{background:#ffffff}".into()),
            paper_card: true,
        },
        (DarkCase::Designed, DarkToggle::Adapted) => DarkPlan { case, toggle, scheme: Scheme::Dark, theme_css: Some(theme_css(true)), paper_card: false },
    }
}
