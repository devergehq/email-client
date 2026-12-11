//! Design-conformance capture: screenshot this process's own windows by
//! window number, so other windows on screen never get in the picture.
//! Used by `RIFFLE_CAPTURE` (scripts/design-diff.sh); not part of the product UI.

use std::path::Path;

/// Window numbers (CGWindowIDs) of this process's visible windows, front first.
pub fn own_window_numbers() -> Vec<u32> {
    #[cfg(target_os = "macos")]
    {
        use objc2::MainThreadMarker;
        use objc2_app_kit::NSApplication;
        let Some(mtm) = MainThreadMarker::new() else { return vec![] };
        let app = NSApplication::sharedApplication(mtm);
        app.orderedWindows().iter().filter(|w| w.isVisible()).map(|w| w.windowNumber() as u32).collect()
    }
    #[cfg(not(target_os = "macos"))]
    {
        vec![]
    }
}

/// Write a PNG of window `number` (without its shadow) to `out`.
pub fn capture_window(number: u32, out: &Path) -> std::io::Result<()> {
    let st = std::process::Command::new("/usr/sbin/screencapture").args(["-x", "-o", &format!("-l{number}")]).arg(out).status()?;
    if st.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("screencapture exited {st}")))
    }
}
