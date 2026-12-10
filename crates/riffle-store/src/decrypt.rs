//! The per-session decrypt directory and external writes (15 REQ-SEC-07,
//! REQ-SEC-37, decisions D47).
//!
//! Every hand-off of decrypted content to another process goes through a
//! `0700` per-session directory, as `0400` files carrying
//! `com.apple.quarantine`:
//! - Quick Look copies are removed when the panel closes
//!   ([`DecryptDir::close_quick_look`]);
//! - Open, Open With, drag out, Copy and "Open in browser" copies persist
//!   until Riffle quits ([`DecryptDir::wipe`], also run on `Drop`);
//! - every launch wipes what a crashed session left before anything else
//!   ([`DecryptDir::start_session`]).
//!
//! Save to Disk / Save All write outside the cache with the same quarantine
//! attribute ([`write_external`]).

use crate::blob::set_mode;
use crate::keys::hex;
use crate::StoreError;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Why a decrypted copy is being handed out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandOff {
    QuickLook,
    Open,
    OpenWith,
    DragOut,
    Copy,
    OpenInBrowser,
}

/// One session's decrypt directory, under `<parent>/<random>`.
#[derive(Debug)]
pub struct DecryptDir {
    parent: PathBuf,
    dir: PathBuf,
    quick_look: Vec<PathBuf>,
    handed_out: Vec<(HandOff, PathBuf)>,
}

impl DecryptDir {
    /// Wipe everything a previous session left under `parent` (crash
    /// recovery), then create this session's `0700` directory. Call at
    /// launch, before any window opens.
    pub fn start_session(parent: impl Into<PathBuf>) -> Result<DecryptDir, StoreError> {
        let parent = parent.into();
        if parent.exists() {
            for e in fs::read_dir(&parent)? {
                let p = e?.path();
                remove_tree_forcing(&p)?;
            }
        }
        fs::create_dir_all(&parent)?;
        set_mode(&parent, 0o700)?;
        let mut r = [0u8; 12];
        getrandom::fill(&mut r).map_err(|e| StoreError::Random(e.to_string()))?;
        let dir = parent.join(format!("session-{}", hex(&r)));
        fs::create_dir(&dir)?;
        set_mode(&dir, 0o700)?;
        Ok(DecryptDir { parent, dir, quick_look: vec![], handed_out: vec![] })
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// Write a decrypted copy for `why`, as a `0400` file named `file_name`
    /// (sanitised) inside its own subdirectory, with the quarantine
    /// attribute. Returns the path to hand to the other process.
    pub fn hand_off(&mut self, why: HandOff, file_name: &str, bytes: &[u8], sender: &str) -> Result<PathBuf, StoreError> {
        let mut r = [0u8; 8];
        getrandom::fill(&mut r).map_err(|e| StoreError::Random(e.to_string()))?;
        let sub = self.dir.join(hex(&r));
        fs::create_dir(&sub)?;
        set_mode(&sub, 0o700)?;
        let path = sub.join(sanitise_file_name(file_name));
        {
            let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
            f.write_all(bytes)?;
            f.sync_all()?;
        }
        set_quarantine(&path, sender)?;
        set_mode(&path, 0o400)?;
        if why == HandOff::QuickLook {
            self.quick_look.push(path.clone());
        }
        self.handed_out.push((why, path.clone()));
        Ok(path)
    }

    /// Every path handed out this session, with its reason (the log of
    /// REQ-SEC-07's acceptance).
    pub fn handed_out(&self) -> &[(HandOff, PathBuf)] {
        &self.handed_out
    }

    /// The Quick Look panel closed: remove its copies. Others remain.
    pub fn close_quick_look(&mut self) -> Result<usize, StoreError> {
        let n = self.quick_look.len();
        for p in self.quick_look.drain(..) {
            if let Some(sub) = p.parent() {
                remove_tree_forcing(sub)?;
            }
        }
        self.handed_out.retain(|(w, _)| *w != HandOff::QuickLook);
        Ok(n)
    }

    /// Remove every copy (on quit). The session directory stays, empty.
    pub fn wipe(&mut self) -> Result<(), StoreError> {
        if self.dir.exists() {
            for e in fs::read_dir(&self.dir)? {
                remove_tree_forcing(&e?.path())?;
            }
        }
        self.quick_look.clear();
        self.handed_out.clear();
        Ok(())
    }

    pub fn parent(&self) -> &Path {
        &self.parent
    }
}

impl Drop for DecryptDir {
    fn drop(&mut self) {
        let _ = self.wipe();
    }
}

/// Write a file for the user outside the cache (Save to Disk, Save All),
/// carrying the quarantine attribute (REQ-SEC-37).
pub fn write_external(dest: &Path, bytes: &[u8], sender: &str) -> Result<(), StoreError> {
    fs::write(dest, bytes)?;
    set_quarantine(dest, sender)
}

/// Keep only a plain file name: no separators, no leading dots.
fn sanitise_file_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = base.chars().map(|c| if c.is_control() || c == ':' { '_' } else { c }).collect();
    let cleaned = cleaned.trim_start_matches('.').trim();
    if cleaned.is_empty() {
        "attachment".into()
    } else {
        cleaned.into()
    }
}

/// `0400` files and `0500`-ish trees need write permission back before
/// they can be removed.
fn remove_tree_forcing(p: &Path) -> Result<(), StoreError> {
    let meta = match fs::symlink_metadata(p) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    if meta.is_dir() {
        set_mode(p, 0o700)?;
        for e in fs::read_dir(p)? {
            remove_tree_forcing(&e?.path())?;
        }
        fs::remove_dir(p)?;
    } else {
        fs::remove_file(p)?;
    }
    Ok(())
}

/// The `com.apple.quarantine` xattr value: `flags;time;agent;event-uuid`.
/// Flags `0081` mark it downloaded by an app; the agent is "Riffle". The
/// sender's address cannot ride in the xattr itself (its fourth field is an
/// event UUID); the origin URL/sender belongs in the LSQuarantine
/// properties, which riffle-platform can additionally set through
/// `NSURLQuarantinePropertiesKey` (reported as a platform need).
pub fn quarantine_value(now_secs: u64, event: [u8; 16]) -> String {
    let h = hex(&event).to_uppercase();
    format!("0081;{now_secs:08x};Riffle;{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// Set `com.apple.quarantine` on macOS. No-op elsewhere (Windows Mark of
/// the Web belongs to riffle-platform).
pub fn set_quarantine(path: &Path, sender: &str) -> Result<(), StoreError> {
    #[cfg(target_os = "macos")]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = sender;
        let mut event = [0u8; 16];
        getrandom::fill(&mut event).map_err(|e| StoreError::Random(e.to_string()))?;
        let value = quarantine_value(now, event);
        let p = CString::new(path.as_os_str().as_bytes()).map_err(|_| StoreError::Other("path has NUL".into()))?;
        let name = CString::new("com.apple.quarantine").expect("static");
        // SAFETY: valid NUL-terminated strings and a live buffer.
        let rc = unsafe {
            libc::setxattr(p.as_ptr(), name.as_ptr(), value.as_ptr() as *const libc::c_void, value.len(), 0, 0)
        };
        if rc != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (path, sender);
    }
    Ok(())
}

/// Read `com.apple.quarantine` (tests, diagnostics).
pub fn read_quarantine(path: &Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let p = CString::new(path.as_os_str().as_bytes()).ok()?;
        let name = CString::new("com.apple.quarantine").ok()?;
        let mut buf = vec![0u8; 512];
        // SAFETY: valid strings, buffer of the stated length.
        let n = unsafe { libc::getxattr(p.as_ptr(), name.as_ptr(), buf.as_mut_ptr() as *mut libc::c_void, buf.len(), 0, 0) };
        if n < 0 {
            return None;
        }
        buf.truncate(n as usize);
        String::from_utf8(buf).ok()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}
