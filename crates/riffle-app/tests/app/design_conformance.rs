//! The inbox design frame, element by element (D133): the app's drawn bounds
//! against the bounds exported from the .pen frame
//! (docs/design/tree/window-unified-inbox-light.bounds.json). Run with
//! `--nocapture` for the full table. A mismatch beyond 2 pt fails.
//!
//! The test platform shapes text with its own metrics, not Core Text, so an
//! element whose size or place follows wrapped text is checked only on the
//! edges text cannot move (the third column: x, y, w, h, and b for the
//! bottom edge). `scripts/design-diff.sh` checks those pixels in the real app.

use gpui::{px, size, TestAppContext};
use riffle_app::app;
use riffle_app::keymap::{Keymap, Platform, Preset};
use riffle_app::state::layout::WindowKind;
use riffle_app::state::mailbox::View;
use riffle_app::views::main::model::{Shared, SharedRef, WindowModel};
use riffle_app::views::main::MainView;
use std::cell::RefCell;
use std::rc::Rc;

/// Design element name → the app's debug selector, for the inbox frame.
const MAP: &[(&str, &str, &str)] = &[
    ("Titlebar", "toolbar", "xywh"),
    ("Toolbar Search", "search", "xywh"),
    ("Sidebar", "sidebar", "xywh"),
    ("Brand Row", "sidebar-brand", "xywh"),
    ("Inbox Item", "sidebar-row-0", "xywh"),
    ("Important Item", "sidebar-row-1", "xywh"),
    ("Other Item", "sidebar-row-2", "xywh"),
    ("Muted Item", "sidebar-row-7", "xh"),
    ("All accounts Item", "sidebar-all-accounts", "xwh"),
    ("Message List", "list", "xywh"),
    ("List Header", "list-header", "xywh"),
    ("Critical Band", "critical-band", "xywh"),
    ("Row 1", "row-0", "xywh"),
    ("Row 2", "row-1", "xywh"),
    ("Account Dot 1", "row-dot-0", "xywh"),
    ("List Footer", "list-footer", "xywh"),
    ("Reading Pane", "reader", "xywh"),
    ("Message Chips", "reader-chips", "xyh"),
    ("Message Subject", "reader-subject", "xywh"),
    ("From Row", "reader-from-0", "xywh"),
    ("Attachment", "attachment-0-0", "xh"),
    ("Metadata Panel", "metadata-panel", "xywh"),
    ("Shortcut Bar", "footer", "xywh"),
    ("Done Shortcut", "footer-hint-0", "xywh"),
    ("Commands Shortcut", "footer-hint-8", "yh"),
    ("Sync Status", "footer-status", "yh"),
    ("Agents Section", "sidebar-agents", "xw"),
    ("Agent Activity", "agent-card-0", "xw"),
];

/// Tolerance in points for x, y, width and height.
const TOL: f32 = 2.0;

fn design() -> Vec<(String, [f32; 4])> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/design/tree/window-unified-inbox-light.bounds.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    v.as_array()
        .unwrap()
        .iter()
        .map(|n| {
            let f = |k: &str| n[k].as_f64().unwrap() as f32;
            (n["name"].as_str().unwrap_or_default().to_string(), [f("x"), f("y"), f("w"), f("h")])
        })
        .collect()
}

#[gpui::test]
fn app_design_inbox_frame_elements_within_2pt(cx: &mut TestAppContext) {
    let mut s = Shared::new(riffle_app::design_capture::mailbox("inbox"), Keymap::defaults(Platform::Mac, Preset::Riffle));
    s.now_ms = riffle_app::design_capture::NOW;
    s.tz_offset_min = riffle_app::design_capture::TZ;
    let shared: SharedRef = Rc::new(RefCell::new(s));
    riffle_app::design_capture::configure_reader();
    let s2 = shared.clone();
    cx.update(|cx| app::init(cx, s2));
    let s3 = shared.clone();
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        let mut m = WindowModel::new(s3, WindowKind::Viewer);
        m.view = View::Important;
        MainView::new(m, None, window, cx)
    });
    vcx.simulate_resize(size(px(1440.), px(944.)));
    vcx.run_until_parked();
    riffle_app::design_capture::show_metadata();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let design = design();
    let mut bad = Vec::new();
    println!("{:<16} {:<14} {:>26} {:>26}", "design", "selector", "design x,y,w,h", "app x,y,w,h");
    for (name, sel, mask) in MAP {
        let d = design.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("{name} not in the frame export")).1;
        let Some(b) = vcx.debug_bounds(sel) else {
            bad.push(format!("{name}: `{sel}` not drawn"));
            continue;
        };
        let a = [f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height)];
        let dims = [('x', d[0], a[0]), ('y', d[1], a[1]), ('w', d[2], a[2]), ('h', d[3], a[3]), ('b', d[1] + d[3], a[1] + a[3])];
        let off = dims.iter().any(|(k, x, y)| mask.contains(*k) && (x - y).abs() > TOL);
        println!("{:<16} {:<14} {:>26} {:>26}{}", name, sel, format!("{:?}", d), format!("{:?}", a.map(|v| v.round())), if off { "  <-- off" } else { "" });
        if off {
            bad.push(format!("{name} ({sel}): design {d:?}, app {:?}", a.map(|v| v.round())));
        }
    }
    assert!(bad.is_empty(), "{} element(s) off the design frame:\n{}", bad.len(), bad.join("\n"));
}
