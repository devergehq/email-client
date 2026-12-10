//! Google accounts composed here, so `riffle-app` adds, signs in and removes them through
//! `riffle-provider`'s trait and this crate's own types, and never names the provider crate
//! (REQ-PRV-01, D120).

use crate::auth::{AccountAuth, Clock, GmailAuth};
use riffle_core::wipe::WipeReport;
use riffle_core::SecretStore;
use riffle_gmail::{GmailProvider, GoogleCredentials, GoogleEndpoints, GoogleOAuthClient};
use riffle_provider::{AccountId, Provider};
use std::sync::Arc;
use url::Url;

/// Opens the system browser for the OAuth consent page.
pub use riffle_gmail::oauth::BrowserOpener;

/// Where an account's Google endpoints are.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GoogleOrigin {
    /// Google's production endpoints.
    #[default]
    Google,
    /// Every endpoint on one origin: the test mock (`test_support::MockGmail::origin`).
    Local(Url),
}

impl GoogleOrigin {
    fn endpoints(&self) -> GoogleEndpoints {
        match self {
            GoogleOrigin::Google => GoogleEndpoints::default(),
            GoogleOrigin::Local(u) => GoogleEndpoints::on_origin(u),
        }
    }
}

/// Everything needed to build one Google account, with no provider-crate types in it.
pub struct GoogleAccountSpec {
    pub account: AccountId,
    /// The account's primary address (the OAuth login hint and send-as primary).
    pub address: String,
    /// The user's own Desktop OAuth client (D2).
    pub client_id: String,
    pub client_secret: String,
    pub origin: GoogleOrigin,
    /// Holds the refresh token under the account's key.
    pub secrets: Arc<dyn SecretStore>,
    pub opener: Arc<dyn BrowserOpener>,
    pub clock: Arc<dyn Clock>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleAccountError(pub String);

impl std::fmt::Display for GoogleAccountError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for GoogleAccountError {}

/// The provider and auth handle for one Google account, ready for
/// `AccountSync::new` (or riffle-app's `Integration::add_account`).
pub fn google_account(spec: GoogleAccountSpec) -> Result<(Arc<dyn Provider>, Arc<dyn AccountAuth>), GoogleAccountError> {
    let client = GoogleOAuthClient::new(&spec.client_id, &spec.client_secret).map_err(|e| GoogleAccountError(e.to_string()))?;
    let endpoints = spec.origin.endpoints();
    let http = riffle_gmail::http_client();
    let creds = Arc::new(GoogleCredentials::new(client, spec.secrets, riffle_gmail::onboarding::refresh_token_key(&spec.account)));
    let provider: Arc<dyn Provider> = Arc::new(GmailProvider::new(http.clone(), endpoints.clone(), creds.clone(), spec.address.clone()));
    let auth: Arc<dyn AccountAuth> =
        Arc::new(GmailAuth { creds, http, endpoints, opener: spec.opener, clock: spec.clock, login_hint: Some(spec.address) });
    Ok((provider, auth))
}

/// The key the account's refresh token is stored under.
pub fn google_refresh_token_key(account: &AccountId) -> riffle_core::SecretKey {
    riffle_gmail::onboarding::refresh_token_key(account)
}

/// "Remove account and wipe" for a Google account (REQ-SEC-28, REQ-SEC-29, REQ-SEC-30):
/// revoke the grant at Google's revoke endpoint first, while the refresh token still exists,
/// then wipe the store and the Keychain items with that outcome in the report. The wipe runs
/// whatever the revoke did; an unreachable Google shows as "Revoke failed" in the report.
pub async fn remove_google_account(
    store: &riffle_store::Store,
    secrets: &dyn SecretStore,
    origin: &GoogleOrigin,
    account: &AccountId,
) -> Result<WipeReport, riffle_store::StoreError> {
    let revoke = riffle_gmail::revoke_grant(&riffle_gmail::http_client(), &origin.endpoints(), secrets, account).await;
    store.wipe_account(account, secrets, revoke)
}
