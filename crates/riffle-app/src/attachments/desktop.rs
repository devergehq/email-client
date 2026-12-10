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

/// macOS through the system's own tools: `open` to open and open with,
/// `open -R` to reveal in Finder, AppleScript to put a file URL on the
/// pasteboard, and `qlmanage -p` for the Quick Look panel. Native bridges
/// (NSWorkspace's app list for Open With, QLPreviewPanel and drag promises)
/// belong in riffle-platform (REQ-PLT-03); until it offers them, the Open
/// With list is empty.
#[derive(Default)]
pub struct MacDesktop;

fn run(cmd: &mut std::process::Command) -> Result<(), String> {
    let s = cmd.status().map_err(|e| e.to_string())?;
    if s.success() {
        Ok(())
    } else {
        Err(format!("{cmd:?}: {s}"))
    }
}

impl Desktop for MacDesktop {
    fn open(&self, path: &Path) -> Result<(), String> {
        run(std::process::Command::new("open").arg(path))
    }
    fn open_url(&self, url: &str) {
        let _ = run(std::process::Command::new("open").arg(url));
    }
    fn open_with(&self, path: &Path, app: &str) -> Result<(), String> {
        run(std::process::Command::new("open").arg("-a").arg(app).arg(path))
    }
    fn apps_for(&self, _path: &Path) -> Vec<String> {
        vec![]
    }
    fn reveal(&self, path: &Path) {
        let _ = run(std::process::Command::new("open").arg("-R").arg(path));
    }
    fn copy_file_url(&self, path: &Path) {
        let p = path.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
        let _ = run(std::process::Command::new("osascript").arg("-e").arg(format!("set the clipboard to (POSIX file \"{p}\")")));
    }
    fn quick_look(&self, items: &[PathBuf], start: usize) {
        let mut ordered: Vec<&PathBuf> = items[start..].iter().collect();
        ordered.extend(&items[..start]);
        let _ = std::process::Command::new("qlmanage").arg("-p").args(ordered).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    }
}
