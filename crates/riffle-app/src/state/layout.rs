//! Columns, narrowing, reader position and window sizes (10, WIN).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Column {
    Sidebar,
    List,
    Reader,
}

pub struct ColumnSpec {
    pub default: f32,
    pub min: f32,
    pub max: f32,
}

pub const SIDEBAR: ColumnSpec = ColumnSpec { default: 224.0, min: 180.0, max: 320.0 };
pub const LIST: ColumnSpec = ColumnSpec { default: 600.0, min: 300.0, max: 720.0 };
pub const READER_MIN: f32 = 420.0;
pub const ICON_RAIL: f32 = 52.0;
pub const DIVIDER_HIT: f32 = 8.0;
pub const READER_BODY_MAX: f32 = 720.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum ReaderPosition {
    #[default]
    Right,
    Below,
    Off,
}

impl ReaderPosition {
    pub const ALL: [ReaderPosition; 3] = [ReaderPosition::Right, ReaderPosition::Below, ReaderPosition::Off];
    pub fn title(self) -> &'static str {
        match self {
            ReaderPosition::Right => "Right",
            ReaderPosition::Below => "Below",
            ReaderPosition::Off => "Off",
        }
    }
}

/// How the window arranges its panes at the current width.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Sidebar, list, reader side by side (or reader below).
    ThreePane,
    /// Sidebar collapsed to a 52 pt icon rail.
    IconRail,
    /// One pane at a time.
    Stacked,
}

/// Per-window layout; persisted (REQ-WIN-05).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub sidebar_width: f32,
    pub list_width: f32,
    pub reader: ReaderPosition,
    /// The person's explicit collapse of the sidebar (remembered apart from auto).
    pub sidebar_hidden: bool,
    pub footer_visible: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Layout { sidebar_width: SIDEBAR.default, list_width: LIST.default, reader: ReaderPosition::Right, sidebar_hidden: false, footer_visible: true }
    }
}

impl Layout {
    fn spec(c: Column) -> &'static ColumnSpec {
        match c {
            Column::Sidebar => &SIDEBAR,
            Column::List => &LIST,
            Column::Reader => &LIST, // the reader is flexible; it is never dragged directly
        }
    }

    pub fn width(&self, c: Column) -> f32 {
        match c {
            Column::Sidebar => self.sidebar_width,
            Column::List => self.list_width,
            Column::Reader => 0.0,
        }
    }

    /// Set a column width, clamped to the table's min and max (REQ-WIN-04).
    pub fn set_width(&mut self, c: Column, w: f32) {
        let s = Self::spec(c);
        let w = w.clamp(s.min, s.max);
        match c {
            Column::Sidebar => self.sidebar_width = w,
            Column::List => self.list_width = w,
            Column::Reader => {}
        }
    }

    /// Divider double-click restores the default width.
    pub fn reset(&mut self, c: Column) {
        let d = Self::spec(c).default;
        self.set_width(c, d);
    }

    /// The narrowing rules (REQ-WIN-06): icon rail below 1246 pt (the sum of
    /// default sidebar, list, minimum reader and two dividers), stacked below 772.
    pub fn mode(&self, window_width: f32) -> Mode {
        if self.reader == ReaderPosition::Off || window_width < ICON_RAIL + LIST.min + READER_MIN {
            Mode::Stacked
        } else if window_width < SIDEBAR.default + LIST.default + READER_MIN + 2.0 {
            Mode::IconRail
        } else {
            Mode::ThreePane
        }
    }

    /// The mode the width alone would give, as if the reader were showing.
    pub fn mode_ignoring_reader(&self, window_width: f32) -> Mode {
        Layout { reader: ReaderPosition::Right, ..self.clone() }.mode(window_width)
    }

    /// The sidebar's drawn width at a window width.
    pub fn sidebar_drawn(&self, window_width: f32) -> f32 {
        match self.mode(window_width) {
            Mode::ThreePane if !self.sidebar_hidden => self.sidebar_width,
            Mode::ThreePane => 0.0,
            Mode::IconRail => {
                if self.sidebar_hidden {
                    0.0
                } else {
                    ICON_RAIL
                }
            }
            // Reader Off on a wide window keeps the sidebar, as the
            // thread-reading design frame draws it (D140); narrowed stacked
            // mode does not.
            Mode::Stacked => {
                let natural = Layout { reader: ReaderPosition::Right, ..self.clone() };
                if self.reader == ReaderPosition::Off && natural.mode(window_width) != Mode::Stacked {
                    natural.sidebar_drawn(window_width)
                } else {
                    0.0
                }
            }
        }
    }
}

/// Window kinds and their sizes (10 "Minimum sizes", REQ-WIN-07).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum WindowKind {
    Viewer,
    Thread,
    Compose,
    Settings,
}

impl WindowKind {
    pub fn min_size(self) -> (f32, f32) {
        match self {
            WindowKind::Viewer => (640.0, 480.0),
            WindowKind::Thread => (480.0, 400.0),
            WindowKind::Compose => (520.0, 400.0),
            WindowKind::Settings => (680.0, 480.0),
        }
    }
    pub fn default_size(self) -> (f32, f32) {
        match self {
            WindowKind::Viewer => (1280.0, 800.0),
            WindowKind::Thread => (820.0, 760.0),
            WindowKind::Compose => (720.0, 640.0),
            WindowKind::Settings => (680.0, 480.0),
        }
    }
}

/// A rectangle in points (x, y, w, h).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Frame {
    fn overlap(&self, o: &Frame) -> f32 {
        let w = (self.x + self.w).min(o.x + o.w) - self.x.max(o.x);
        let h = (self.y + self.h).min(o.y + o.h) - self.y.max(o.y);
        if w <= 0.0 || h <= 0.0 { 0.0 } else { w * h }
    }

    /// 10 Limitations: a frame not at least 50 % on a connected screen moves
    /// to the main screen at its default size, centred.
    pub fn rescue(self, screens: &[Frame], main: Frame, kind: WindowKind) -> Frame {
        let area = self.w * self.h;
        let visible: f32 = screens.iter().map(|s| self.overlap(s)).sum();
        if area > 0.0 && visible / area >= 0.5 {
            return self;
        }
        let (w, h) = kind.default_size();
        let (w, h) = (w.min(main.w), h.min(main.h));
        Frame { x: main.x + (main.w - w) / 2.0, y: main.y + (main.h - h) / 2.0, w, h }
    }
}
