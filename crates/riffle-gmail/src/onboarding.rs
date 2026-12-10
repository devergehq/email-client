//! Google onboarding: the "In production" checklist gate (REQ-PRV-05), the one shared
//! OAuth client for every Google account with a per-account override (D2, decisions.md
//! D41, REQ-PRV-32), and the rule that Riffle ships no client ID (REQ-PRV-03).

use crate::oauth::{ClientError, GoogleOAuthClient};
use riffle_provider::secrets::SecretStore;
use riffle_provider::AccountId;
use serde::{Deserialize, Serialize};

/// Cloud Console Audience page, where the publishing status is set.
pub const AUDIENCE_PAGE_URL: &str = "https://console.cloud.google.com/auth/audience";
/// Cloud Console Credentials page (client restore, REQ-PRV-30).
pub const CREDENTIALS_PAGE_URL: &str = "https://console.cloud.google.com/apis/credentials";

pub const IN_PRODUCTION_ITEM: &str = "Publishing status: In production";

/// The SecretStore item holding the shared Google client.
pub const SHARED_CLIENT_KEY: &str = "google-oauth-client/shared";

pub fn override_client_key(account: &AccountId) -> String {
    format!("google-oauth-client/account/{account}")
}

pub fn refresh_token_key(account: &AccountId) -> String {
    format!("google-refresh-token/{account}")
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientRef(pub String);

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
        self.secrets.get(SHARED_CLIENT_KEY).is_none()
    }

    fn put(&self, key: &str, c: &GoogleOAuthClient) {
        let s = StoredClient { client_id: c.client_id.clone(), client_secret: c.client_secret.clone() };
        self.secrets.set(key, serde_json::to_vec(&s).expect("serialise").as_slice());
    }

    /// Stores the shared client entered at the first Google account.
    pub fn set_shared(&self, client: &GoogleOAuthClient) -> ClientRef {
        self.put(SHARED_CLIENT_KEY, client);
        ClientRef(SHARED_CLIENT_KEY.into())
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
            None => (!self.needs_client_entry()).then(|| ClientRef(SHARED_CLIENT_KEY.into())),
        }
    }

    pub fn load(&self, r: &ClientRef) -> Option<GoogleOAuthClient> {
        let bytes = self.secrets.get(&r.0)?;
        let s: StoredClient = serde_json::from_slice(&bytes).ok()?;
        GoogleOAuthClient::new(&s.client_id, &s.client_secret).ok()
    }
}
