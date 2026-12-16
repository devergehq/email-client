//! The design-parity probe (docs/design/PARITY.md). `.probe(selector)` names
//! a text element for the parity tests: it sets the element's debug selector
//! and records the text style the element itself carries (size, weight and
//! colour, read back from its style), so the tests compare what is drawn,
//! not a second copy of it. Debug builds only; release builds just name it.

use gpui::{AbsoluteLength, InteractiveElement, Styled};
use std::cell::RefCell;
use std::collections::HashMap;

/// A probed element's text style, as set on the element.
#[derive(Clone, Debug, PartialEq)]
pub struct TextProbe {
    pub size: Option<f32>,
    pub weight: Option<f32>,
    /// `#RRGGBB` (alpha dropped when opaque, else `#RRGGBBAA`).
    pub colour: Option<String>,
}

thread_local! {
    static PROBES: RefCell<HashMap<String, TextProbe>> = RefCell::new(HashMap::new());
}

/// The style recorded for `selector` by the last render that built it.
pub fn text_style(selector: &str) -> Option<TextProbe> {
    PROBES.with(|p| p.borrow().get(selector).cloned())
}

/// Forget every recorded style (before a render under test).
pub fn clear() {
    PROBES.with(|p| p.borrow_mut().clear());
}

/// `#RRGGBB` for a colour.
pub fn hex(c: gpui::Hsla) -> String {
    let r: gpui::Rgba = c.into();
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    if b(r.a) == 255 {
        format!("#{:02X}{:02X}{:02X}", b(r.r), b(r.g), b(r.b))
    } else {
        format!("#{:02X}{:02X}{:02X}{:02X}", b(r.r), b(r.g), b(r.b), b(r.a))
    }
}

pub trait Probe: Styled + InteractiveElement + Sized {
    /// Name this element `selector` and, in debug builds, record its text style.
    fn probe(mut self, selector: impl Into<String>) -> Self {
        let selector = selector.into();
        if cfg!(debug_assertions) {
            let t = &self.style().text;
            let size = t.font_size.map(|s| match s {
                AbsoluteLength::Pixels(p) => f32::from(p),
                AbsoluteLength::Rems(r) => f32::from(r.to_pixels(gpui::px(16.))),
            });
            let probe = TextProbe { size, weight: t.font_weight.map(|w| w.0), colour: t.color.map(hex) };
            PROBES.with(|p| p.borrow_mut().insert(selector.clone(), probe));
        }
        self.debug_selector(move || selector.clone())
    }
}

impl<T: Styled + InteractiveElement> Probe for T {}
