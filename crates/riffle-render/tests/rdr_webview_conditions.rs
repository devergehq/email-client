//! REQ-RDR-30 and REQ-RDR-31 are conditional on the WebView renderer being chosen (D121).
//! This test proves the condition does not hold in this build: the selected renderer is
//! not WebView, and no WebView crate is linked anywhere in the workspace.

use riffle_render::{Renderer, SELECTED_RENDERER};

#[test]
fn rdr_30_rdr_31_webview_conditions_do_not_hold_blitz_selected_and_no_webview_linked() {
    assert_ne!(SELECTED_RENDERER, Renderer::WebView, "WebView chosen: RDR-30/31 now need real tests");
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"))
        .expect("workspace Cargo.lock");
    // WebKit bindings end in "-web-kit"; wry, webkit2gtk and webview2-com are the other WebView crates.
    for webview_crate in ["\"wry\"", "-web-kit\"", "\"webkit2gtk\"", "\"webview2-com\""] {
        assert!(
            !lock.lines().any(|l| l.starts_with("name = ") && l.ends_with(webview_crate)),
            "{webview_crate} is linked although RDR-30/31's WebView path is not selected"
        );
    }
}
