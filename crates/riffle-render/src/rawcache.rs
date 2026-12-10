//! Raw source at rest (REQ-RDR-33, REQ-SEC-06): fetched on demand, cached only
//! as AES-256-GCM ciphertext under the SEC cache key; "Save as .eml" writes the
//! exact bytes with the quarantine attribute.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const NONCE_LEN: usize = 12;

/// Encrypted raw-source cache. The 32-byte key is derived from the cache root key by riffle-store.
pub struct RawSourceCache {
    dir: PathBuf,
    cipher: Aes256Gcm,
}

fn name_for(message_id: &str) -> String {
    message_id.bytes().map(|b| format!("{b:02x}")).collect::<String>() + ".raw"
}

impl RawSourceCache {
    pub fn new(dir: PathBuf, key: &[u8; 32]) -> Self {
        Self { dir, cipher: Aes256Gcm::new_from_slice(key).expect("32-byte key") }
    }

    pub fn put(&self, message_id: &str, raw: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let mut nonce = [0u8; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|e| io::Error::other(e.to_string()))?;
        let ct = self
            .cipher
            .encrypt(&Nonce::from(nonce), raw)
            .map_err(|_| io::Error::other("encrypt"))?;
        let mut out = nonce.to_vec();
        out.extend_from_slice(&ct);
        let tmp = self.dir.join(format!(".{}.tmp", name_for(message_id)));
        fs::write(&tmp, out)?;
        fs::rename(tmp, self.dir.join(name_for(message_id)))
    }

    pub fn get(&self, message_id: &str) -> io::Result<Option<Vec<u8>>> {
        let p = self.dir.join(name_for(message_id));
        let data = match fs::read(p) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        if data.len() < NONCE_LEN {
            return Err(io::Error::other("short"));
        }
        let (n, ct) = data.split_at(NONCE_LEN);
        self.cipher
            .decrypt(&Nonce::try_from(n).map_err(|_| io::Error::other("nonce"))?, ct)
            .map(Some)
            .map_err(|_| io::Error::other("decrypt"))
    }
}

/// "Save as .eml": the exact decoded bytes, with `com.apple.quarantine`.
pub fn save_eml(path: &Path, raw: &[u8]) -> io::Result<()> {
    fs::write(path, raw)?;
    crate::quarantine::mark(path)
}
