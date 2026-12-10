//! Logging (REQ-PLT-23): `tracing` to rotated files in `~/Library/Logs/Riffle/` (7 files of
//! 10 MB), with message bodies, tokens and email addresses redacted before anything reaches
//! disk.
//!
//! Redaction happens twice: fields whose name marks them sensitive (`body`, `token`, …) are
//! never formatted, and every formatted line is scrubbed of email addresses and Google token
//! shapes (`ya29.…`, `1//…`) whatever field they arrived in.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use regex::Regex;
use tracing_subscriber::fmt::format::{debug_fn, Writer};
use tracing_subscriber::fmt::MakeWriter;

pub const LOG_FILE: &str = "riffle.log";
pub const MAX_FILES: usize = 7;
pub const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

/// Fields that are never written, whatever their value.
pub const SENSITIVE_FIELDS: [&str; 9] = [
    "body", "html", "text", "token", "access_token", "refresh_token", "password", "secret", "raw",
];

/// `~/Library/Logs/Riffle`.
pub fn default_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Logs/Riffle"))
}

fn patterns() -> &'static [(Regex, &'static str)] {
    static P: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    P.get_or_init(|| {
        vec![
            (Regex::new(r"ya29\.[A-Za-z0-9._\-]*").unwrap(), "<token>"),
            (Regex::new(r"1//[A-Za-z0-9._\-]*").unwrap(), "<token>"),
            (Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+").unwrap(), "<email>"),
            // Anything left that could be half an address.
            (Regex::new(r"@").unwrap(), "(at)"),
        ]
    })
}

/// Scrubs one formatted log line.
pub fn redact(line: &str) -> String {
    let mut out = line.to_string();
    for (re, with) in patterns() {
        out = re.replace_all(&out, *with).into_owned();
    }
    out
}

struct Rotation {
    dir: PathBuf,
    max_files: usize,
    max_bytes: u64,
    file: File,
    size: u64,
}

impl Rotation {
    fn path(dir: &Path, i: usize) -> PathBuf {
        if i == 0 {
            dir.join(LOG_FILE)
        } else {
            dir.join(format!("{LOG_FILE}.{i}"))
        }
    }

    fn rotate(&mut self) -> io::Result<()> {
        let _ = std::fs::remove_file(Self::path(&self.dir, self.max_files - 1));
        for i in (0..self.max_files - 1).rev() {
            let from = Self::path(&self.dir, i);
            if from.exists() {
                std::fs::rename(&from, Self::path(&self.dir, i + 1))?;
            }
        }
        self.file = OpenOptions::new().create(true).append(true).open(Self::path(&self.dir, 0))?;
        self.size = 0;
        Ok(())
    }

    fn write_line(&mut self, bytes: &[u8]) -> io::Result<()> {
        if self.size > 0 && self.size + bytes.len() as u64 > self.max_bytes {
            self.rotate()?;
        }
        self.file.write_all(bytes)?;
        self.size += bytes.len() as u64;
        Ok(())
    }
}

/// A `MakeWriter` producing redacted, size-rotated log files.
#[derive(Clone)]
pub struct RotatingRedactedWriter {
    inner: Arc<Mutex<Rotation>>,
}

impl RotatingRedactedWriter {
    pub fn new(dir: &Path) -> io::Result<Self> {
        Self::with_limits(dir, MAX_FILES, MAX_FILE_BYTES)
    }

    pub fn with_limits(dir: &Path, max_files: usize, max_bytes: u64) -> io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let path = Rotation::path(dir, 0);
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let size = file.metadata()?.len();
        Ok(RotatingRedactedWriter {
            inner: Arc::new(Mutex::new(Rotation {
                dir: dir.to_path_buf(),
                max_files: max_files.max(1),
                max_bytes,
                file,
                size,
            })),
        })
    }
}

/// Buffers one event and writes it, redacted, when dropped.
pub struct EventWriter {
    inner: Arc<Mutex<Rotation>>,
    buf: Vec<u8>,
}

impl Write for EventWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.buf.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for EventWriter {
    fn drop(&mut self) {
        if self.buf.is_empty() {
            return;
        }
        let line = redact(&String::from_utf8_lossy(&self.buf));
        if let Ok(mut r) = self.inner.lock() {
            let _ = r.write_line(line.as_bytes());
        }
    }
}

impl<'a> MakeWriter<'a> for RotatingRedactedWriter {
    type Writer = EventWriter;
    fn make_writer(&'a self) -> EventWriter {
        EventWriter { inner: self.inner.clone(), buf: Vec::new() }
    }
}

/// The subscriber Riffle installs: redacting fields, no ANSI colours, rotated files.
pub fn subscriber(writer: RotatingRedactedWriter) -> impl tracing::Subscriber + Send + Sync {
    let fields = debug_fn(|w: &mut Writer<'_>, field: &tracing::field::Field, value: &dyn std::fmt::Debug| {
        let name = field.name();
        if SENSITIVE_FIELDS.contains(&name) {
            write!(w, "{name}=<redacted> ")
        } else if name == "message" {
            write!(w, "{value:?} ")
        } else {
            write!(w, "{name}={value:?} ")
        }
    });
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_target(true)
        .fmt_fields(fields)
        .with_writer(writer)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("RIFFLE_LOG")
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .finish()
}

/// Installs the global subscriber writing to `dir` (normally [`default_dir`]).
pub fn init(dir: &Path) -> io::Result<()> {
    let writer = RotatingRedactedWriter::new(dir)?;
    tracing::subscriber::set_global_default(subscriber(writer))
        .map_err(|e| io::Error::other(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_all(dir: &Path) -> String {
        let mut s = String::new();
        for e in std::fs::read_dir(dir).unwrap() {
            s.push_str(&std::fs::read_to_string(e.unwrap().path()).unwrap());
        }
        s
    }

    #[test]
    fn plt_23_logs_contain_no_addresses_tokens_or_bodies() {
        let dir = tempfile::tempdir().unwrap();
        let writer = RotatingRedactedWriter::new(dir.path()).unwrap();
        tracing::subscriber::with_default(subscriber(writer), || {
            tracing::info!(account = "patrick@example.com", "synced 12 messages for patrick@example.com");
            tracing::warn!(token = "ya29.a0AfB_secret", "refresh failed");
            tracing::info!("refreshed with ya29.a0AfB_inline and 1//0gLongRefreshToken-x");
            tracing::info!(body = "Dear Patrick, the merger closes Friday", "rendered body");
            tracing::error!(error = ?"SMTP 550 <bob@client.com.au> rejected", "send failed");
        });
        let logs = read_all(dir.path());
        assert!(logs.contains("synced 12 messages"), "events are written: {logs}");
        let leak = Regex::new(r"@|ya29\.|1//").unwrap();
        assert!(!leak.is_match(&logs), "leaked: {logs}");
        assert!(!logs.contains("merger closes"), "body leaked: {logs}");
        assert!(logs.contains("body=<redacted>"));
    }

    #[test]
    fn plt_23_rotation_keeps_seven_files_within_size() {
        let dir = tempfile::tempdir().unwrap();
        let writer = RotatingRedactedWriter::with_limits(dir.path(), MAX_FILES, 2_000).unwrap();
        tracing::subscriber::with_default(subscriber(writer), || {
            for i in 0..2_000 {
                tracing::info!(n = i, "line {i} padding padding padding padding");
            }
        });
        let files: Vec<_> = std::fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap()).collect();
        assert_eq!(files.len(), 7);
        for f in &files {
            assert!(f.metadata().unwrap().len() <= 2_000);
        }
        assert!(dir.path().join("riffle.log.6").exists());
        assert!(!dir.path().join("riffle.log.7").exists());
        assert_eq!((MAX_FILES, MAX_FILE_BYTES), (7, 10 * 1024 * 1024));
    }
}
