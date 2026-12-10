//! Google onboarding: the "In production" checklist gate (REQ-PRV-05), the one shared
//! OAuth client for every Google account with a per-account override (D2, decisions.md
//! D41, REQ-PRV-32), and the rule that Riffle ships no client ID (REQ-PRV-03).

use crate::oauth::{ClientError, GoogleOAuthClient};
use riffle_core::{AccountId, SecretKey, SecretKind, SecretStore, SecretValue};
use serde::{Deserialize, Serialize};

/// Cloud Console Audience page, where the publishing status is set.
pub const AUDIENCE_PAGE_URL: &str = "https://console.cloud.google.com/auth/audience";
/// Cloud Console Credentials page (client restore, REQ-PRV-30).
pub const CREDENTIALS_PAGE_URL: &str = "https://console.cloud.google.com/apis/credentials";

pub const IN_PRODUCTION_ITEM: &str = "Publishing status: In production";

/// The SecretStore item holding the shared Google client (ID and secret).
pub fn shared_client_key() -> SecretKey {
    SecretKey::new(SecretKind::GoogleClientSecret).named("shared")
}

/// An account's own client, for the optional Internal-project override.
pub fn override_client_key(account: &AccountId) -> SecretKey {
    SecretKey::for_account(SecretKind::GoogleClientSecret, account.clone()).named("override")
}

/// The account's refresh token item. One per account: a re-auth replaces it.
pub fn refresh_token_key(account: &AccountId) -> SecretKey {
    SecretKey::for_account(SecretKind::GoogleRefreshToken, account.clone())
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OnboardingError {
    #[error("confirm \"{IN_PRODUCTION_ITEM}\" first")]
    NotConfirmedInProduction,
    #[error(transparent)]
    Client(#[from] ClientError),
}

/// A checklist item the user must tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecklistItem {
    pub label: &'static str,
    pub link: &'static str,
    pub checked: bool,
}

/// The client step of Add Google Account.
#[derive(Debug, Clone, Default)]
pub struct ClientStep {
    pub in_production_confirmed: bool,
    pub client_id: String,
    pub client_secret: String,
}

impl ClientStep {
    pub fn checklist(&self) -> Vec<ChecklistItem> {
        vec![ChecklistItem { label: IN_PRODUCTION_ITEM, link: AUDIENCE_PAGE_URL, checked: self.in_production_confirmed }]
    }

    /// Passes the step only with the item ticked and a non-empty client ID and secret.
    pub fn submit(&self) -> Result<GoogleOAuthClient, OnboardingError> {
        if !self.in_production_confirmed {
            return Err(OnboardingError::NotConfirmedInProduction);
        }
        Ok(GoogleOAuthClient::new(&self.client_id, &self.client_secret)?)
    }
}

#[derive(Serialize, Deserialize)]
struct StoredClient {
    client_id: String,
    client_secret: String,
}

/// Which SecretStore item an account's OAuth client lives in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientRef(pub SecretKey);

/// The shared Google client and per-account overrides.
pub struct GoogleClientRegistry<'a> {
    secrets: &'a dyn SecretStore,
}

impl<'a> GoogleClientRegistry<'a> {
    pub fn new(secrets: &'a dyn SecretStore) -> Self {
        Self { secrets }
    }

    /// Whether Add Google Account must show the client ID step. Only the first time.
    pub fn needs_client_entry(&self) -> bool {
        !matches!(self.secrets.get(&shared_client_key()), Ok(Some(_)))
    }

    fn put(&self, key: &SecretKey, c: &GoogleOAuthClient) {
        let s = StoredClient { client_id: c.client_id.clone(), client_secret: c.client_secret.clone() };
        let _ = self.secrets.put(key, &SecretValue::new(serde_json::to_vec(&s).expect("serialise")));
    }

    /// Stores the shared client entered at the first Google account.
    pub fn set_shared(&self, client: &GoogleOAuthClient) -> ClientRef {
        self.put(&shared_client_key(), client);
        ClientRef(shared_client_key())
    }

    /// The client reference a newly added account stores: the shared client, or an
    /// account-specific override (an optional Internal project).
    pub fn client_ref_for(&self, account: &AccountId, override_client: Option<&GoogleOAuthClient>) -> Option<ClientRef> {
        match override_client {
            Some(c) => {
                let key = override_client_key(account);
                self.put(&key, c);
                Some(ClientRef(key))
            }
            None => (!self.needs_client_entry()).then(|| ClientRef(shared_client_key())),
        }
    }

    pub fn load(&self, r: &ClientRef) -> Option<GoogleOAuthClient> {
        let v = self.secrets.get(&r.0).ok()??;
        let s: StoredClient = serde_json::from_slice(v.expose()).ok()?;
        GoogleOAuthClient::new(&s.client_id, &s.client_secret).ok()
    }
}
