//! Every hand-off of an attachment to another process or to the user's disk
//! (06 "The cache holds ciphertext only"): plaintext goes only to the `0700`
//! per-session decrypt directory (as `0400` files) or to a destination the
//! user chose, and every file carries `com.apple.quarantine` naming Riffle
//! (REQ-ATT-10, REQ-ATT-33).

use super::desktop::Desktop;
use super::names::{sanitise, unique_path};
use super::preview::{route, Route};
use super::risk::{self, Assessment};
use riffle_store::attachments::{AttachmentRecord, Risk};
use riffle_store::decrypt::write_external;
use riffle_store::{DecryptDir, HandOff, StoreError};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Quick Look's open panel: the decrypted items and the current one.
#[derive(Clone, Debug)]
pub struct QuickLook {
    pub ids: Vec<String>,
    pub paths: Vec<PathBuf>,
    pub current: usize,
}

/// The outcome of Open or Open with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opened {
    /// A dangerous file: confirm first; the text names the real type.
    NeedsConfirm(String),
    Opened(PathBuf),
    /// HTML and SVG open in Riffle's sanitised preview, not another app.
    Preview,
}

pub struct Handoff {
    pub decrypt: DecryptDir,
    pub desktop: Box<dyn Desktop>,
    /// The last-used save folder (initially Downloads).
    pub last_folder: PathBuf,
    /// The most recent saved copy per attachment id (Reveal).
    pub saved: BTreeMap<String, PathBuf>,
    /// The last Open With choice per file extension.
    pub open_with_choice: BTreeMap<String, String>,
    pub quick_look: Option<QuickLook>,
}

fn ext(r: &AttachmentRecord) -> String {
    risk::extension(&r.filename).unwrap_or_default()
}

impl Handoff {
    pub fn new(decrypt: DecryptDir, desktop: Box<dyn Desktop>, downloads: PathBuf) -> Self {
        Handoff { decrypt, desktop, last_folder: downloads, saved: BTreeMap::new(), open_with_choice: BTreeMap::new(), quick_look: None }
    }

    /// Open the Quick Look panel on `items` (the message's attachments), at
    /// `start`. HTML and SVG never go to Quick Look (REQ-ATT-36).
    pub fn quick_look(&mut self, items: &[(AttachmentRecord, Vec<u8>)], start: usize) -> Result<Option<&QuickLook>, StoreError> {
        self.close_quick_look()?;
        let mut ids = vec![];
        let mut paths = vec![];
        let mut current = 0;
        for (i, (r, bytes)) in items.iter().enumerate() {
            if route(r) != Route::QuickLook {
                continue;
            }
            if i == start {
                current = paths.len();
            }
            paths.push(self.decrypt.hand_off(HandOff::QuickLook, &r.filename, bytes, &r.sender)?);
            ids.push(r.id.clone());
        }
        if paths.is_empty() {
            return Ok(None);
        }
        self.desktop.quick_look(&paths, current);
        self.quick_look = Some(QuickLook { ids, paths, current });
        Ok(self.quick_look.as_ref())
    }

    /// The panel's own next / previous.
    pub fn quick_look_step(&mut self, forward: bool) -> Option<&QuickLook> {
        let q = self.quick_look.as_mut()?;
        let n = q.paths.len();
        q.current = if forward { (q.current + 1) % n } else { (q.current + n - 1) % n };
        self.quick_look.as_ref()
    }

    /// The panel closed: delete its copies; returns the id whose chip takes focus.
    pub fn close_quick_look(&mut self) -> Result<Option<String>, StoreError> {
        let Some(q) = self.quick_look.take() else { return Ok(None) };
        self.decrypt.close_quick_look()?;
        Ok(q.ids.get(q.current).cloned())
    }

    fn check(&self, r: &AttachmentRecord, a: &Assessment, confirmed: bool) -> Option<Opened> {
        if route(r) == Route::RiffleSheet {
            return Some(Opened::Preview);
        }
        if (a.level == Risk::Dangerous || r.risk == Risk::Dangerous) && !confirmed {
            return Some(Opened::NeedsConfirm(format!(
                "“{}” is {}. Open it anyway?",
                r.filename,
                risk::real_type(&r.filename, r.sniffed_type.as_deref())
            )));
        }
        None
    }

    /// Open with the default app (REQ-ATT-12: a dangerous file asks first).
    pub fn open(&mut self, r: &AttachmentRecord, bytes: &[u8], a: &Assessment, confirmed: bool) -> Result<Opened, StoreError> {
        if let Some(o) = self.check(r, a, confirmed) {
            return Ok(o);
        }
        let p = self.decrypt.hand_off(HandOff::Open, &r.filename, bytes, &r.sender)?;
        let _ = self.desktop.open(&p);
        Ok(Opened::Opened(p))
    }

    /// The Open With list: the system's apps, the remembered one first (REQ-ATT-09).
    pub fn apps_for(&self, r: &AttachmentRecord) -> Vec<String> {
        let probe = PathBuf::from(format!("/tmp/probe.{}", ext(r)));
        let mut apps = self.desktop.apps_for(&probe);
        if let Some(choice) = self.open_with_choice.get(&ext(r)) {
            if let Some(i) = apps.iter().position(|a| a == choice) {
                let c = apps.remove(i);
                apps.insert(0, c);
            }
        }
        apps
    }

    pub fn open_with(&mut self, r: &AttachmentRecord, bytes: &[u8], a: &Assessment, app: &str, confirmed: bool) -> Result<Opened, StoreError> {
        if let Some(o) = self.check(r, a, confirmed) {
            return Ok(o);
        }
        let p = self.decrypt.hand_off(HandOff::OpenWith, &r.filename, bytes, &r.sender)?;
        let _ = self.desktop.open_with(&p, app);
        self.open_with_choice.insert(ext(r), app.to_string());
        Ok(Opened::Opened(p))
    }

    /// Save to the last-used folder, no panel (REQ-ATT-28). Returns the path
    /// and the toast text.
    pub fn save(&mut self, r: &AttachmentRecord, bytes: &[u8]) -> Result<(PathBuf, String), StoreError> {
        let dir = self.last_folder.clone();
        let p = self.save_into(r, bytes, &dir)?;
        Ok((p.clone(), format!("Saved to {}", p.display())))
    }

    /// Save As…: the panel chose `dest` (a full path); its folder becomes the last-used one.
    pub fn save_as(&mut self, r: &AttachmentRecord, bytes: &[u8], dest: &Path) -> Result<PathBuf, StoreError> {
        write_external(dest, bytes, &r.sender)?;
        if let Some(d) = dest.parent() {
            self.last_folder = d.to_path_buf();
        }
        self.saved.insert(r.id.clone(), dest.to_path_buf());
        Ok(dest.to_path_buf())
    }

    fn save_into(&mut self, r: &AttachmentRecord, bytes: &[u8], dir: &Path) -> Result<PathBuf, StoreError> {
        let p = unique_path(dir, &sanitise(&r.filename));
        write_external(&p, bytes, &r.sender)?;
        self.saved.insert(r.id.clone(), p.clone());
        Ok(p)
    }

    /// Save every attachment of a message into `dir`, never overwriting (REQ-ATT-08).
    pub fn save_all(&mut self, items: &[(AttachmentRecord, Vec<u8>)], dir: &Path) -> Result<Vec<PathBuf>, StoreError> {
        let mut out = vec![];
        for (r, b) in items {
            out.push(self.save_into(r, b, dir)?);
        }
        self.last_folder = dir.to_path_buf();
        Ok(out)
    }

    /// Copy: a decrypted copy's file URL on the pasteboard (REQ-ATT-29).
    pub fn copy(&mut self, r: &AttachmentRecord, bytes: &[u8]) -> Result<PathBuf, StoreError> {
        let p = self.decrypt.hand_off(HandOff::Copy, &r.filename, bytes, &r.sender)?;
        self.desktop.copy_file_url(&p);
        Ok(p)
    }

    /// Whether Reveal is enabled: a saved copy still exists at its recorded path.
    pub fn can_reveal(&self, id: &str) -> bool {
        self.saved.get(id).is_some_and(|p| p.exists())
    }

    /// Reveal the last saved copy in Finder (REQ-ATT-30); never the cache.
    pub fn reveal(&self, id: &str) -> bool {
        match self.saved.get(id).filter(|p| p.exists()) {
            Some(p) => {
                self.desktop.reveal(p);
                true
            }
            None => false,
        }
    }

    /// Drag out: the file URL offered alongside the promise, for targets that
    /// ignore promises. Only for cached bytes, and only in the decrypt
    /// directory (REQ-ATT-06).
    pub fn drag_file_url(&mut self, r: &AttachmentRecord, cached: Option<&[u8]>) -> Result<Option<PathBuf>, StoreError> {
        match cached {
            Some(b) => Ok(Some(self.decrypt.hand_off(HandOff::DragOut, &r.filename, b, &r.sender)?)),
            None => Ok(None),
        }
    }

    /// The promise is fulfilled at drop time: the plaintext goes straight to
    /// the drop folder, with the collision rule and quarantine.
    pub fn fulfil_promise(&mut self, r: &AttachmentRecord, bytes: &[u8], drop_dir: &Path) -> Result<PathBuf, StoreError> {
        let p = unique_path(drop_dir, &sanitise(&r.filename));
        write_external(&p, bytes, &r.sender)?;
        Ok(p)
    }

    /// Add to Calendar: an `.ics` opened in the default calendar app.
    pub fn add_to_calendar(&mut self, r: &AttachmentRecord, bytes: &[u8]) -> Result<PathBuf, StoreError> {
        let p = self.decrypt.hand_off(HandOff::Open, &r.filename, bytes, &r.sender)?;
        let _ = self.desktop.open(&p);
        Ok(p)
    }
}
