//! A local stand-in for 15's `SecretStore` trait, which `riffle-core` will declare and
//! `riffle-platform` implements (Keychain). Replace with the core trait when it lands.

use std::collections::HashMap;
use std::sync::Mutex;

pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Option<Vec<u8>>;
    fn set(&self, key: &str, value: &[u8]);
    fn delete(&self, key: &str);
}

/// In-memory store for tests and headless runs.
#[derive(Default)]
pub struct MemorySecretStore {
    items: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemorySecretStore {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn keys(&self) -> Vec<String> {
        let mut k: Vec<_> = self.items.lock().unwrap().keys().cloned().collect();
        k.sort();
        k
    }
}

impl SecretStore for MemorySecretStore {
    fn get(&self, key: &str) -> Option<Vec<u8>> {
        self.items.lock().unwrap().get(key).cloned()
    }
    fn set(&self, key: &str, value: &[u8]) {
        self.items.lock().unwrap().insert(key.to_string(), value.to_vec());
    }
    fn delete(&self, key: &str) {
        self.items.lock().unwrap().remove(key);
    }
}
