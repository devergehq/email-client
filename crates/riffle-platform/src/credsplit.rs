//! Splitting secrets over numbered Credential Manager entries (15 D1, REQ-SEC-03, REQ-PLT-06).
//!
//! Windows refuses credential blobs over `CRED_MAX_CREDENTIAL_BLOB_SIZE` (2,560 bytes).
//! A secret is stored as entries `Riffle/<account>/0`, `/1`, … each at most that size, plus a
//! header entry `Riffle/<account>` holding the chunk count. Reads join the chunks in order.
//! The backend (`CredWriteW` / `CredReadW` / `CredDeleteW` in `windows.rs`) only moves blobs.

use crate::secrets::{SecretError, SecretKey, SecretStore};

pub const CRED_MAX_CREDENTIAL_BLOB_SIZE: usize = 2560;

/// Raw generic-credential operations, one blob per target name.
pub trait CredentialBackend: Send + Sync {
    fn write(&self, target: &str, blob: &[u8]) -> Result<(), SecretError>;
    fn read(&self, target: &str) -> Result<Option<Vec<u8>>, SecretError>;
    fn delete(&self, target: &str) -> Result<(), SecretError>;
}

/// A `SecretStore` over any [`CredentialBackend`], splitting large secrets.
pub struct SplitCredentialStore<B> {
    backend: B,
    prefix: String,
}

impl<B: CredentialBackend> SplitCredentialStore<B> {
    pub fn new(backend: B) -> Self {
        SplitCredentialStore { backend, prefix: "Riffle".into() }
    }

    pub fn backend(&self) -> &B {
        &self.backend
    }

    fn header(&self, key: &SecretKey) -> String {
        format!("{}/{}", self.prefix, key.account_attr())
    }

    fn chunk(&self, key: &SecretKey, i: usize) -> String {
        format!("{}/{}/{}", self.prefix, key.account_attr(), i)
    }

    fn count(&self, key: &SecretKey) -> Result<Option<usize>, SecretError> {
        let Some(raw) = self.backend.read(&self.header(key))? else { return Ok(None) };
        let text = String::from_utf8(raw).map_err(|_| SecretError::Os(-1))?;
        text.trim().parse::<usize>().map(Some).map_err(|_| SecretError::Os(-1))
    }
}

impl<B: CredentialBackend> SecretStore for SplitCredentialStore<B> {
    fn get(&self, key: &SecretKey) -> Result<Option<Vec<u8>>, SecretError> {
        let Some(n) = self.count(key)? else { return Ok(None) };
        let mut out = Vec::new();
        for i in 0..n {
            match self.backend.read(&self.chunk(key, i))? {
                Some(part) => out.extend_from_slice(&part),
                // A missing chunk means a torn write: treat the secret as absent.
                None => return Ok(None),
            }
        }
        Ok(Some(out))
    }

    fn set(&self, key: &SecretKey, value: &[u8]) -> Result<(), SecretError> {
        let old = self.count(key)?.unwrap_or(0);
        let chunks: Vec<&[u8]> = if value.is_empty() {
            vec![&[][..]]
        } else {
            value.chunks(CRED_MAX_CREDENTIAL_BLOB_SIZE).collect()
        };
        for (i, part) in chunks.iter().enumerate() {
            self.backend.write(&self.chunk(key, i), part)?;
        }
        self.backend.write(&self.header(key), chunks.len().to_string().as_bytes())?;
        for i in chunks.len()..old {
            self.backend.delete(&self.chunk(key, i))?;
        }
        Ok(())
    }

    fn delete(&self, key: &SecretKey) -> Result<(), SecretError> {
        let n = self.count(key)?.unwrap_or(0);
        self.backend.delete(&self.header(key))?;
        for i in 0..n {
            self.backend.delete(&self.chunk(key, i))?;
        }
        Ok(())
    }
}

/// An in-memory backend that enforces the Windows blob limit, as `CredWriteW` does.
#[derive(Default)]
pub struct MemoryCredentialBackend {
    pub entries: std::sync::Mutex<std::collections::BTreeMap<String, Vec<u8>>>,
}

impl CredentialBackend for MemoryCredentialBackend {
    fn write(&self, target: &str, blob: &[u8]) -> Result<(), SecretError> {
        if blob.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE {
            // ERROR_INVALID_PARAMETER, what CredWriteW returns for an oversized blob.
            return Err(SecretError::Os(87));
        }
        self.entries.lock().unwrap().insert(target.to_string(), blob.to_vec());
        Ok(())
    }
    fn read(&self, target: &str) -> Result<Option<Vec<u8>>, SecretError> {
        Ok(self.entries.lock().unwrap().get(target).cloned())
    }
    fn delete(&self, target: &str) -> Result<(), SecretError> {
        self.entries.lock().unwrap().remove(target);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::SecretKind;

    #[test]
    fn plt_06_windows_4kb_secret_round_trips_over_two_numbered_entries() {
        let store = SplitCredentialStore::new(MemoryCredentialBackend::default());
        let key = SecretKey::new(SecretKind::MicrosoftRefreshToken, "acct-ms");
        let secret: Vec<u8> = (0..4096u32).map(|i| (i * 7 % 251) as u8).collect();
        store.set(&key, &secret).unwrap();
        assert_eq!(store.get(&key).unwrap().unwrap(), secret);

        let entries = store.backend().entries.lock().unwrap();
        let numbered: Vec<_> = entries
            .keys()
            .filter(|k| k.starts_with("Riffle/microsoft-refresh:acct-ms/"))
            .collect();
        assert_eq!(numbered, ["Riffle/microsoft-refresh:acct-ms/0", "Riffle/microsoft-refresh:acct-ms/1"]);
        assert!(entries.values().all(|b| b.len() <= CRED_MAX_CREDENTIAL_BLOB_SIZE));
    }

    #[test]
    fn plt_06_windows_shrinking_secret_removes_stale_chunks() {
        let store = SplitCredentialStore::new(MemoryCredentialBackend::default());
        let key = SecretKey::new(SecretKind::MicrosoftRefreshToken, "a");
        store.set(&key, &vec![1u8; 6000]).unwrap();
        store.set(&key, b"short").unwrap();
        assert_eq!(store.get(&key).unwrap().unwrap(), b"short");
        assert_eq!(store.backend().entries.lock().unwrap().len(), 2);
        store.delete(&key).unwrap();
        assert!(store.backend().entries.lock().unwrap().is_empty());
        assert_eq!(store.get(&key).unwrap(), None);
    }
}
