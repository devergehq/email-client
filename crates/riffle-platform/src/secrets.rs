//! Keychain item addressing for `riffle_core::SecretStore` (15 D1, REQ-PLT-06, REQ-SEC-01).
//!
//! `riffle-core` declares the trait; this crate implements it. [`KeychainSpec`] is the single
//! description of how an item is addressed: the macOS backend builds its `SecItem*`
//! dictionaries from [`KeychainSpec::attributes`] and nothing else, so the tests that read
//! those attributes check the same values the OS receives.

pub use riffle_core::{SecretKey, SecretKind, SecretStore, SecretStoreError, SecretValue};

use crate::identity;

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
            service: riffle_core::secret::KEYCHAIN_SERVICE.to_string(),
            access_group: Some(identity::keychain_access_group(team_id)),
            data_protection: true,
        }
    }

    /// A dev build (`debug_assertions`, unsigned or ad-hoc signed): the file-based login
    /// keychain under `dev.riffle.` service names, which needs no entitlement (15 D1).
    pub fn dev() -> Self {
        KeychainSpec {
            service: format!("{}{}", riffle_core::secret::DEV_SERVICE_PREFIX, riffle_core::secret::KEYCHAIN_SERVICE),
            access_group: None,
            data_protection: false,
        }
    }

    /// The spec this build uses (see [`KeychainSpec::select`]).
    pub fn for_this_build() -> Result<Self, SecretStoreError> {
        Self::select(cfg!(debug_assertions), identity::team_id())
    }

    /// Dev builds use the login keychain; release builds the data-protection Keychain. A
    /// release build with no Team ID cannot hold the entitlement, so it refuses rather than
    /// falling back (15 D1).
    pub fn select(debug_build: bool, team_id: Option<&str>) -> Result<Self, SecretStoreError> {
        match (debug_build, team_id) {
            (true, _) => Ok(KeychainSpec::dev()),
            (false, Some(team)) => Ok(KeychainSpec::release(team)),
            (false, None) => Err(SecretStoreError::MissingEntitlement),
        }
    }

    /// Attributes shared by every Riffle item (used to list them).
    pub fn base_attributes(&self) -> Vec<KeychainAttr> {
        let mut attrs = vec![
            KeychainAttr::ClassGenericPassword,
            KeychainAttr::Service(self.service.clone()),
            KeychainAttr::UseDataProtectionKeychain(self.data_protection),
            KeychainAttr::Synchronizable(false),
        ];
        if let Some(group) = &self.access_group {
            attrs.push(KeychainAttr::AccessGroup(group.clone()));
        }
        attrs
    }

    /// Attributes identifying `key` (used for lookups, updates and deletes).
    pub fn attributes(&self, key: &SecretKey) -> Vec<KeychainAttr> {
        let mut attrs = self.base_attributes();
        attrs.push(KeychainAttr::Account(key.item_account()));
        attrs
    }

    /// Attributes for creating `key`: the lookup attributes plus the accessibility class.
    pub fn add_attributes(&self, key: &SecretKey) -> Vec<KeychainAttr> {
        let mut attrs = self.attributes(key);
        attrs.push(KeychainAttr::AccessibleAfterFirstUnlockThisDeviceOnly);
        attrs
    }
}

/// Parses a `kSecAttrAccount` value (`<kind>/<account>/<name>`, `-` for none) back into a key.
pub fn parse_item_account(s: &str) -> Option<SecretKey> {
    let (slug, rest) = s.split_once('/')?;
    let (account, name) = rest.rsplit_once('/')?;
    let kind = SecretKind::ALL.into_iter().find(|k| k.slug() == slug)?;
    Some(SecretKey {
        kind,
        account: (account != "-").then(|| account.into()),
        name: (name != "-").then(|| name.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plt_06_release_spec_uses_data_protection_keychain_with_team_group() {
        let spec = KeychainSpec::release("ABCDE12345");
        let key = SecretKey::for_account(SecretKind::GoogleRefreshToken, "acct-1".into());
        let attrs = spec.add_attributes(&key);
        assert!(attrs.contains(&KeychainAttr::ClassGenericPassword));
        assert!(attrs.contains(&KeychainAttr::Service("Riffle".into())));
        assert!(attrs.contains(&KeychainAttr::UseDataProtectionKeychain(true)));
        assert!(attrs.contains(&KeychainAttr::AccessGroup(
            "ABCDE12345.com.devergehq.riffle.shared".into()
        )));
        assert!(attrs.contains(&KeychainAttr::AccessibleAfterFirstUnlockThisDeviceOnly));
        assert!(attrs.contains(&KeychainAttr::Synchronizable(false)));
        assert!(attrs.contains(&KeychainAttr::Account("google-refresh/acct-1/-".into())));
    }

    #[test]
    fn plt_06_dev_spec_never_uses_the_shared_group() {
        let spec = KeychainSpec::dev();
        let attrs = spec.attributes(&SecretKey::cache_root());
        assert!(attrs.contains(&KeychainAttr::UseDataProtectionKeychain(false)));
        assert!(attrs.contains(&KeychainAttr::Service("dev.riffle.Riffle".into())));
        assert!(!attrs.iter().any(|a| matches!(a, KeychainAttr::AccessGroup(_))));
    }

    #[test]
    fn plt_06_release_build_never_falls_back_to_login_keychain() {
        assert_eq!(KeychainSpec::select(false, None), Err(SecretStoreError::MissingEntitlement));
        assert!(KeychainSpec::select(false, Some("T")).unwrap().data_protection);
        assert!(!KeychainSpec::select(true, Some("T")).unwrap().data_protection);
    }

    #[test]
    fn plt_06_every_d1_secret_kind_maps_to_a_distinct_parseable_item() {
        let spec = KeychainSpec::release("T");
        let mut seen = std::collections::HashSet::new();
        for kind in SecretKind::ALL {
            let key = SecretKey::for_account(kind, "acct".into()).named("n");
            let account = key.item_account();
            assert!(seen.insert(account.clone()));
            assert_eq!(parse_item_account(&account), Some(key.clone()));
            assert!(spec.attributes(&key).contains(&KeychainAttr::Service("Riffle".into())));
        }
        assert_eq!(seen.len(), 9);
        assert_eq!(parse_item_account(&SecretKey::cache_root().item_account()), Some(SecretKey::cache_root()));
    }
}
