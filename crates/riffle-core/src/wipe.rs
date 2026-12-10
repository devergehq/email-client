//! "Remove account and wipe" (15 REQ-SEC-28, REQ-SEC-29, REQ-SEC-30).
//!
//! The order is: read the refresh token, revoke at the provider (riffle-gmail
//! calls `oauth2.googleapis.com/revoke`; Microsoft has no per-token revoke,
//! so its tokens are deleted and the app-permissions page opened), delete
//! the account's `SecretStore` items, then wipe the store (riffle-store).
//! The [`WipeReport`] records each step for the user.

/// What happened to the provider grant.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RevokeOutcome {
    /// The provider's revoke endpoint accepted the token.
    Revoked,
    /// No revoke endpoint (Microsoft): tokens deleted, and the user is sent
    /// to this page to remove the grant.
    TokensDeletedRemoveGrantAt(String),
    /// Revoke failed (offline, provider error); tokens are still deleted.
    Failed(String),
}

/// The report shown after a wipe and offered for copying (REQ-SEC-30).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct WipeReport {
    pub account_email: String,
    pub revoke: Option<RevokeOutcome>,
    pub secrets_deleted: usize,
    /// (table, rows deleted), in a stable order.
    pub rows_deleted: Vec<(String, usize)>,
    pub files_deleted: usize,
    pub audit_kept_redacted: usize,
}

impl WipeReport {
    pub fn total_rows(&self) -> usize {
        self.rows_deleted.iter().map(|(_, n)| n).sum()
    }

    /// The plain-text report (the "Copy" button copies exactly this).
    pub fn to_text(&self) -> String {
        let mut s = format!("Wiped {}\n", self.account_email);
        s += &match &self.revoke {
            Some(RevokeOutcome::Revoked) => "Access revoked at the provider\n".to_string(),
            Some(RevokeOutcome::TokensDeletedRemoveGrantAt(url)) => {
                format!("Tokens deleted; remove Riffle's access at {url}\n")
            }
            Some(RevokeOutcome::Failed(why)) => format!("Revoke failed ({why}); tokens deleted\n"),
            None => "No provider grant to revoke\n".to_string(),
        };
        s += &format!("Keychain items deleted: {}\n", self.secrets_deleted);
        s += &format!("Rows deleted: {}\n", self.total_rows());
        for (t, n) in &self.rows_deleted {
            s += &format!("  {t}: {n}\n");
        }
        s += &format!("Cache files deleted: {}\n", self.files_deleted);
        s += &format!("Audit entries kept (redacted): {}\n", self.audit_kept_redacted);
        s
    }
}
