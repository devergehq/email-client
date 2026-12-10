//! The `SecretStore` trait and the Keychain item description (15 D1, REQ-PLT-06, REQ-SEC-01).
//!
//! 15 D1 says `riffle-core` declares `SecretStore`. Until the core worker lands it, the trait is
//! declared here with the same shape, and `riffle-platform` implements it; it moves to a
//! re-export once `riffle_core::SecretStore` exists.
//!
//! [`KeychainSpec`] is the single description of how an item is addressed. The macOS backend
//! builds its `SecItem*` dictionaries from [`KeychainSpec::attributes`] and nothing else, so the
//! tests that read those attributes check the same values the OS receives.

use std::fmt;

use crate::identity;

/// Every secret kind 15 D1 lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SecretKind {
    GoogleRefreshToken,
    GoogleClientSecret,
    MicrosoftRefreshToken,
    ImapPassword,
    JmapToken,
    ImapOAuthRefreshToken,
    CacheRootKey,
    McpClientToken,
    ModelApiKey,
}

impl SecretKind {
    pub const ALL: [SecretKind; 9] = [
        SecretKind::GoogleRefreshToken,
        SecretKind::GoogleClientSecret,
        SecretKind::MicrosoftRefreshToken,
        SecretKind::ImapPassword,
        SecretKind::JmapToken,
        SecretKind::ImapOAuthRefreshToken,
        SecretKind::CacheRootKey,
        SecretKind::McpClientToken,
        SecretKind::ModelApiKey,
    ];

    pub fn tag(self) -> &'static str {
        match self {
            SecretKind::GoogleRefreshToken => "google-refresh",
            SecretKind::GoogleClientSecret => "google-client-secret",
            SecretKind::MicrosoftRefreshToken => "microsoft-refresh",
            SecretKind::ImapPassword => "imap-password",
            SecretKind::JmapToken => "jmap-token",
            SecretKind::ImapOAuthRefreshToken => "imap-oauth-refresh",
            SecretKind::CacheRootKey => "cache-root-key",
            SecretKind::McpClientToken => "mcp-client-token",
            SecretKind::ModelApiKey => "model-api-key",
        }
    }
}

/// Which secret: its kind plus the account, client or endpoint it belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SecretKey {
    pub kind: SecretKind,
    /// Account id, OAuth client id, MCP client name or endpoint id. Empty for singletons
    /// such as the cache root key.
    pub owner: String,
}

impl SecretKey {
    pub fn new(kind: SecretKind, owner: impl Into<String>) -> Self {
        SecretKey { kind, owner: owner.into() }
    }

    /// The `kSecAttrAccount` / credential target suffix: `<kind>:<owner>`.
    pub fn account_attr(&self) -> String {
        format!("{}:{}", self.kind.tag(), self.owner)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretError {
    /// `errSecMissingEntitlement` (-34018): no provisioning profile authorises the access
    /// group. A release build refuses to store secrets and shows an error at launch (15 D1).
    MissingEntitlement,
    /// The Keychain is locked or user interaction was refused.
    Unavailable(String),
    Os(i64),
    Unsupported,
}

impl fmt::Display for SecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SecretError::MissingEntitlement => write!(
                f,
                "this build is not entitled to Riffle's Keychain access group (errSecMissingEntitlement)"
            ),
            SecretError::Unavailable(why) => write!(f, "secret store unavailable: {why}"),
            SecretError::Os(code) => write!(f, "secret store error {code}"),
            SecretError::Unsupported => write!(f, "no secret store on this platform"),
        }
    }
}

impl std::error::Error for SecretError {}

/// The only way Riffle stores secrets (15 D1). Values are bytes; tokens are UTF-8.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &SecretKey) -> Result<Option<Vec<u8>>, SecretError>;
    /// Creates or replaces the item.
    fn set(&self, key: &SecretKey, value: &[u8]) -> Result<(), SecretError>;
    /// Removes the item; absent items are not an error.
    fn delete(&self, key: &SecretKey) -> Result<(), SecretError>;
}

/// The Keychain attributes Riffle sets on, and matches against, every item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeychainAttr {
    /// `kSecClass = kSecClassGenericPassword`.
    ClassGenericPassword,
    /// `kSecAttrService`.
    Service(String),
    /// `kSecAttrAccount`.
    Account(String),
    /// `kSecAttrAccessGroup`.
    AccessGroup(String),
    /// `kSecUseDataProtectionKeychain`.
    UseDataProtectionKeychain(bool),
    /// `kSecAttrAccessible = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` (set on add).
    AccessibleAfterFirstUnlockThisDeviceOnly,
    /// `kSecAttrSynchronizable = false`: never iCloud Keychain.
    Synchronizable(bool),
}

/// How the Keychain backend addresses items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeychainSpec {
    pub service: String,
    pub access_group: Option<String>,
    pub data_protection: bool,
}

impl KeychainSpec {
    /// A release build: the data-protection Keychain with Riffle's Team-ID access group.
    pub fn release(team_id: &str) -> Self {
        KeychainSpec {
            service: identity::KEYCHAIN_SERVICE.to_string(),
            access_group: Some(identity::keychain_access_group(team_id)),
            data_protection: true,
        }
    }

    /// A dev build (`debug_assertions`, unsigned or ad-hoc signed): the file-based login
    /// keychain under `dev.riffle.` service names, which needs no entitlement (15 D1).
    pub fn dev() -> Self {
        KeychainSpec {
            service: identity::DEV_KEYCHAIN_SERVICE.to_string(),
            access_group: None,
            data_protection: false,
        }
    }

    /// The spec this build uses: release when a Team ID was compiled in and debug assertions
    /// are off, dev otherwise. A release build never falls back to the login keychain.
    pub fn for_this_build() -> Result<Self, SecretError> {
        Self::select(cfg!(debug_assertions), identity::team_id())
    }

    /// The selection rule behind [`KeychainSpec::for_this_build`].
    pub fn select(debug_build: bool, team_id: Option<&str>) -> Result<Self, SecretError> {
        match (debug_build, team_id) {
            (true, _) => Ok(KeychainSpec::dev()),
            (false, Some(team)) => Ok(KeychainSpec::release(team)),
            // A release build with no Team ID cannot hold the entitlement: refuse, never fall back.
            (false, None) => Err(SecretError::MissingEntitlement),
        }
    }

    /// Attributes identifying `key` (used for lookups, updates and deletes).
    pub fn attributes(&self, key: &SecretKey) -> Vec<KeychainAttr> {
        let mut attrs = vec![
            KeychainAttr::ClassGenericPassword,
            KeychainAttr::Service(self.service.clone()),
            KeychainAttr::Account(key.account_attr()),
            KeychainAttr::UseDataProtectionKeychain(self.data_protection),
            KeychainAttr::Synchronizable(false),
        ];
        if let Some(group) = &self.access_group {
            attrs.push(KeychainAttr::AccessGroup(group.clone()));
        }
        attrs
    }

    /// Attributes for creating `key`: the lookup attributes plus the accessibility class.
    pub fn add_attributes(&self, key: &SecretKey) -> Vec<KeychainAttr> {
        let mut attrs = self.attributes(key);
        attrs.push(KeychainAttr::AccessibleAfterFirstUnlockThisDeviceOnly);
        attrs
    }
}

/// An in-memory `SecretStore`, for tests in crates that need one.
#[derive(Default)]
pub struct MemorySecretStore {
    items: std::sync::Mutex<std::collections::HashMap<SecretKey, Vec<u8>>>,
}

impl SecretStore for MemorySecretStore {
    fn get(&self, key: &SecretKey) -> Result<Option<Vec<u8>>, SecretError> {
        Ok(self.items.lock().unwrap().get(key).cloned())
    }
    fn set(&self, key: &SecretKey, value: &[u8]) -> Result<(), SecretError> {
        self.items.lock().unwrap().insert(key.clone(), value.to_vec());
        Ok(())
    }
    fn delete(&self, key: &SecretKey) -> Result<(), SecretError> {
        self.items.lock().unwrap().remove(key);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plt_06_release_spec_uses_data_protection_keychain_with_team_group() {
        let spec = KeychainSpec::release("ABCDE12345");
        let key = SecretKey::new(SecretKind::GoogleRefreshToken, "acct-1");
        let attrs = spec.add_attributes(&key);
        assert!(attrs.contains(&KeychainAttr::ClassGenericPassword));
        assert!(attrs.contains(&KeychainAttr::Service("Riffle".into())));
        assert!(attrs.contains(&KeychainAttr::UseDataProtectionKeychain(true)));
        assert!(attrs.contains(&KeychainAttr::AccessGroup(
            "ABCDE12345.com.devergehq.riffle.shared".into()
        )));
        assert!(attrs.contains(&KeychainAttr::AccessibleAfterFirstUnlockThisDeviceOnly));
        assert!(attrs.contains(&KeychainAttr::Synchronizable(false)));
        assert!(attrs.contains(&KeychainAttr::Account("google-refresh:acct-1".into())));
    }

    #[test]
    fn plt_06_dev_spec_never_uses_the_shared_group() {
        let spec = KeychainSpec::dev();
        let attrs = spec.attributes(&SecretKey::new(SecretKind::CacheRootKey, ""));
        assert!(attrs.contains(&KeychainAttr::UseDataProtectionKeychain(false)));
        assert!(attrs.contains(&KeychainAttr::Service("dev.riffle.Riffle".into())));
        assert!(!attrs.iter().any(|a| matches!(a, KeychainAttr::AccessGroup(_))));
    }

    #[test]
    fn plt_06_release_build_never_falls_back_to_login_keychain() {
        assert_eq!(KeychainSpec::select(false, None), Err(SecretError::MissingEntitlement));
        assert!(KeychainSpec::select(false, Some("T")).unwrap().data_protection);
        assert!(!KeychainSpec::select(true, Some("T")).unwrap().data_protection);
    }

    #[test]
    fn plt_06_every_d1_secret_kind_has_a_distinct_item() {
        let spec = KeychainSpec::release("T");
        let accounts: std::collections::HashSet<_> = SecretKind::ALL
            .iter()
            .map(|k| SecretKey::new(*k, "x").account_attr())
            .collect();
        assert_eq!(accounts.len(), 9);
        let store = MemorySecretStore::default();
        for kind in SecretKind::ALL {
            let key = SecretKey::new(kind, "x");
            store.set(&key, kind.tag().as_bytes()).unwrap();
            assert!(spec.attributes(&key).contains(&KeychainAttr::Service("Riffle".into())));
        }
        for kind in SecretKind::ALL {
            let got = store.get(&SecretKey::new(kind, "x")).unwrap().unwrap();
            assert_eq!(got, kind.tag().as_bytes());
        }
    }
}
