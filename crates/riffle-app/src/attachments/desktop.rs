//! What attachments ask of the desktop: open, open with, the apps that can
//! open a file, reveal in Finder, the pasteboard and the Quick Look panel.
//! [`MacDesktop`] is the real one; [`RecordingDesktop`] records calls for tests.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub trait Desktop: Send + Sync {
    fn open(&self, path: &Path) -> Result<(), String>;
    /// Open a URL in the default browser (cloud chips).
    fn open_url(&self, url: &str);
    fn open_with(&self, path: &Path, app: &str) -> Result<(), String>;
    /// Display names of the apps the system says can open `path` (Finder's Open With).
    fn apps_for(&self, path: &Path) -> Vec<String>;
    fn reveal(&self, path: &Path);
    /// Put `path` on the pasteboard as a file URL.
    fn copy_file_url(&self, path: &Path);
    /// Show the Quick Look panel on `items`, starting at `start`.
    fn quick_look(&self, items: &[PathBuf], start: usize);
}

impl<T: Desktop> Desktop for std::sync::Arc<T> {
    fn open(&self, path: &Path) -> Result<(), String> {
        (**self).open(path)
    }
    fn open_url(&self, url: &str) {
        (**self).open_url(url)
    }
    fn open_with(&self, path: &Path, app: &str) -> Result<(), String> {
        (**self).open_with(path, app)
    }
    fn apps_for(&self, path: &Path) -> Vec<String> {
        (**self).apps_for(path)
    }
    fn reveal(&self, path: &Path) {
        (**self).reveal(path)
    }
    fn copy_file_url(&self, path: &Path) {
        (**self).copy_file_url(path)
    }
    fn quick_look(&self, items: &[PathBuf], start: usize) {
        (**self).quick_look(items, start)
    }
}

/// Every call, for tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Open(PathBuf),
    OpenUrl(String),
    OpenWith(PathBuf, String),
    Reveal(PathBuf),
    Copy(PathBuf),
    QuickLook(Vec<PathBuf>, usize),
}

#[derive(Default)]
pub struct RecordingDesktop {
    pub calls: Mutex<Vec<Call>>,
    /// The apps `apps_for` reports, per extension.
    pub apps: Mutex<Vec<(String, Vec<String>)>>,
}

impl RecordingDesktop {
    pub fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
}

impl Desktop for RecordingDesktop {
    fn open(&self, path: &Path) -> Result<(), String> {
        self.calls.lock().unwrap().push(Call::Open(path.to_path_buf()));
        Ok(())
    }
    fn open_url(&self, url: &str) {
        self.calls.lock().unwrap().push(Call::OpenUrl(url.into()));
    }
    fn open_with(&self, path: &Path, app: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(Call::OpenWith(path.to_path_buf(), app.into()));
        Ok(())
    }
    fn apps_for(&self, path: &Path) -> Vec<String> {
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        self.apps.lock().unwrap().iter().find(|(e, _)| *e == ext).map(|(_, a)| a.clone()).unwrap_or_default()
    }
    fn reveal(&self, path: &Path) {
        self.calls.lock().unwrap().push(Call::Reveal(path.to_path_buf()));
    }
    fn copy_file_url(&self, path: &Path) {
        self.calls.lock().unwrap().push(Call::Copy(path.to_path_buf()));
    }
    fn quick_look(&self, items: &[PathBuf], start: usize) {
        self.calls.lock().unwrap().push(Call::QuickLook(items.to_vec(), start));
    }
}

/// macOS: NSWorkspace for the app list, reveal and the pasteboard; `open(1)`
/// for opening; `qlmanage -p` for the Quick Look panel until the GPUI
/// responder-chain bridge (REQ-ATT-32) lands.
#[derive(Default)]
pub struct MacDesktop;

#[cfg(target_os = "macos")]
mod mac {
    use objc2_app_kit::{NSPasteboard, NSWorkspace};
    use objc2_foundation::{NSArray, NSString, NSURL};
    use std::path::Path;

    fn url(path: &Path) -> objc2::rc::Retained<NSURL> {
        NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()))
    }

    pub fn apps_for(path: &Path) -> Vec<String> {
        let ws = NSWorkspace::sharedWorkspace();
        let apps = ws.URLsForApplicationsToOpenURL(&url(path));
        apps.iter().filter_map(|u| u.path()).map(|p| p.to_string()).collect()
    }

    pub fn reveal(path: &Path) {
        let ws = NSWorkspace::sharedWorkspace();
        ws.activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&[url(path)]));
    }

    pub fn copy(path: &Path) {
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        let u = url(path);
        let objs = NSArray::from_retained_slice(&[objc2::runtime::ProtocolObject::from_retained(u)]);
        pb.writeObjects(&objs);
    }
}

impl Desktop for MacDesktop {
    fn open(&self, path: &Path) -> Result<(), String> {
        std::process::Command::new("open").arg(path).status().map_err(|e| e.to_string()).and_then(|s| if s.success() { Ok(()) } else { Err(format!("open: {s}")) })
    }
    fn open_url(&self, url: &str) {
        let _ = std::process::Command::new("open").arg(url).status();
    }
    fn open_with(&self, path: &Path, app: &str) -> Result<(), String> {
        std::process::Command::new("open").arg("-a").arg(app).arg(path).status().map_err(|e| e.to_string()).and_then(|s| if s.success() { Ok(()) } else { Err(format!("open -a: {s}")) })
    }
    #[cfg(target_os = "macos")]
    fn apps_for(&self, path: &Path) -> Vec<String> {
        mac::apps_for(path)
    }
    #[cfg(not(target_os = "macos"))]
    fn apps_for(&self, _path: &Path) -> Vec<String> {
        vec![]
    }
    #[cfg(target_os = "macos")]
    fn reveal(&self, path: &Path) {
        mac::reveal(path)
    }
    #[cfg(not(target_os = "macos"))]
    fn reveal(&self, _path: &Path) {}
    #[cfg(target_os = "macos")]
    fn copy_file_url(&self, path: &Path) {
        mac::copy(path)
    }
    #[cfg(not(target_os = "macos"))]
    fn copy_file_url(&self, _path: &Path) {}
    fn quick_look(&self, items: &[PathBuf], start: usize) {
        let mut ordered: Vec<&PathBuf> = items[start..].iter().collect();
        ordered.extend(&items[..start]);
        let _ = std::process::Command::new("qlmanage").arg("-p").args(ordered).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    }
}
