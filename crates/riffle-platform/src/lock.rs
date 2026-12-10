//! `writer.lock` (14 Process model, D85): the app holds an exclusive `flock` on
//! `<store dir>/writer.lock` for its whole life; `riffle-sendd` tries it non-blocking and exits
//! at once if the app holds it. `riffle-store` and `riffle-sendd` both use this type.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const LOCK_FILE: &str = "writer.lock";
/// How long the app waits at launch for a `riffle-sendd` run to finish (Process model).
pub const APP_HANDOVER_WAIT: Duration = Duration::from_secs(30);

/// An exclusive hold on `writer.lock`. Released when dropped (the fd closes).
#[derive(Debug)]
pub struct WriterLock {
    _file: File,
    path: PathBuf,
}

impl WriterLock {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Takes the lock without blocking. `Ok(None)` means another holder has it.
    pub fn try_acquire(store_dir: &Path) -> std::io::Result<Option<WriterLock>> {
        std::fs::create_dir_all(store_dir)?;
        let path = store_dir.join(LOCK_FILE);
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path)?;
        if sys::try_lock_exclusive(&file)? {
            Ok(Some(WriterLock { _file: file, path }))
        } else {
            Ok(None)
        }
    }

    /// Retries until `timeout`, calling `waiting` once if the first try fails (the app shows
    /// "Finishing scheduled send…" then).
    pub fn acquire_within(
        store_dir: &Path,
        timeout: Duration,
        mut waiting: impl FnMut(),
    ) -> std::io::Result<Option<WriterLock>> {
        let start = Instant::now();
        let mut told = false;
        loop {
            if let Some(lock) = Self::try_acquire(store_dir)? {
                return Ok(Some(lock));
            }
            if !told {
                waiting();
                told = true;
            }
            if start.elapsed() >= timeout {
                return Ok(None);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

#[cfg(unix)]
mod sys {
    use std::fs::File;
    use std::os::fd::AsRawFd;

    pub fn try_lock_exclusive(file: &File) -> std::io::Result<bool> {
        // SAFETY: valid fd.
        let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if rc == 0 {
            return Ok(true);
        }
        let err = std::io::Error::last_os_error();
        if err.raw_os_error() == Some(libc::EWOULDBLOCK) {
            Ok(false)
        } else {
            Err(err)
        }
    }
}

#[cfg(not(unix))]
mod sys {
    use std::fs::File;

    pub fn try_lock_exclusive(file: &File) -> std::io::Result<bool> {
        match file.try_lock() {
            Ok(()) => Ok(true),
            Err(std::fs::TryLockError::WouldBlock) => Ok(false),
            Err(std::fs::TryLockError::Error(e)) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plt_25_writer_lock_is_exclusive_and_released_on_drop() {
        let dir = tempfile::tempdir().unwrap();
        let held = WriterLock::try_acquire(dir.path()).unwrap().expect("first holder");
        assert!(WriterLock::try_acquire(dir.path()).unwrap().is_none());
        drop(held);
        assert!(WriterLock::try_acquire(dir.path()).unwrap().is_some());
    }

    #[test]
    fn plt_25_app_waits_for_running_sendd_then_takes_lock() {
        let dir = tempfile::tempdir().unwrap();
        let sendd = WriterLock::try_acquire(dir.path()).unwrap().unwrap();
        let releaser = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            drop(sendd);
        });
        let mut shown = 0;
        let lock = WriterLock::acquire_within(dir.path(), APP_HANDOVER_WAIT, || shown += 1).unwrap();
        releaser.join().unwrap();
        assert!(lock.is_some());
        assert_eq!(shown, 1, "\"Finishing scheduled send…\" shown once");
    }
}
