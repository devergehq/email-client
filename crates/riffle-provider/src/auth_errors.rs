//! Provider OAuth errors, classified per 02 "Error-to-state mapping".

use serde::{Deserialize, Serialize};

/// Why an account cannot authenticate. `riffle-sync` maps each to an account state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthFailure {
    /// The grant is gone; one-key re-auth can fix it (`needs_reauth`).
    InvalidGrant { code: String },
    /// An admin policy, allow-list or Conditional Access blocks the app (`blocked_by_admin`).
    BlockedByAdmin { code: String, conditional_access: bool },
    /// The OAuth client itself is deleted, disabled or rotated (`client_invalid`).
    ClientInvalid { code: String },
}

impl AuthFailure {
    pub fn code(&self) -> &str {
        match self {
            AuthFailure::InvalidGrant { code }
            | AuthFailure::BlockedByAdmin { code, .. }
            | AuthFailure::ClientInvalid { code } => code,
        }
    }
}

/// When the error happened: Microsoft maps `AADSTS65001` differently on refresh and on an
/// interactive sign-in (REQ-PRV-09).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthPhase {
    Refresh,
    Interactive,
}

/// Classifies a Google OAuth error body (`{"error": "...", "error_description": "..."}`).
/// Returns `None` for errors that are not auth-state errors (for example `invalid_request`).
pub fn classify_google_oauth_error(error: &str) -> Option<AuthFailure> {
    let code = error.to_string();
    match error {
        "invalid_grant" => Some(AuthFailure::InvalidGrant { code }),
        "invalid_client" | "deleted_client" | "unauthorized_client" | "disabled_client" => {
            Some(AuthFailure::ClientInvalid { code })
        }
        "admin_policy_enforced" | "access_denied" => {
            Some(AuthFailure::BlockedByAdmin { code, conditional_access: false })
        }
        _ => None,
    }
}

/// Classifies a Microsoft identity platform error, using the `AADSTS` code in
/// `error_description` where present.
pub fn classify_microsoft_oauth_error(
    error: &str,
    error_description: &str,
    phase: AuthPhase,
) -> Option<AuthFailure> {
    let aadsts = error_description
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|t| t.starts_with("AADSTS"))
        .map(str::to_string);
    if let Some(code) = aadsts {
        return match code.as_str() {
            "AADSTS53003" => Some(AuthFailure::BlockedByAdmin { code, conditional_access: true }),
            "AADSTS90094" | "AADSTS90095" => {
                Some(AuthFailure::BlockedByAdmin { code, conditional_access: false })
            }
            "AADSTS700016" | "AADSTS7000112" => Some(AuthFailure::ClientInvalid { code }),
            // On refresh the consent grant was removed: the user can usually consent again.
            "AADSTS65001" if phase == AuthPhase::Refresh => Some(AuthFailure::InvalidGrant { code }),
            "AADSTS65001" => Some(AuthFailure::BlockedByAdmin { code, conditional_access: false }),
            "AADSTS50076" | "AADSTS50079" | "AADSTS50173" | "AADSTS70000" => {
                Some(AuthFailure::InvalidGrant { code })
            }
            _ if error == "invalid_grant" || error == "interaction_required" => {
                Some(AuthFailure::InvalidGrant { code })
            }
            _ => None,
        };
    }
    match error {
        "invalid_grant" | "interaction_required" => {
            Some(AuthFailure::InvalidGrant { code: error.to_string() })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_table() {
        assert!(matches!(classify_google_oauth_error("invalid_grant"), Some(AuthFailure::InvalidGrant { .. })));
        for c in ["invalid_client", "deleted_client", "unauthorized_client", "disabled_client"] {
            assert!(matches!(classify_google_oauth_error(c), Some(AuthFailure::ClientInvalid { .. })), "{c}");
        }
        assert!(matches!(
            classify_google_oauth_error("admin_policy_enforced"),
            Some(AuthFailure::BlockedByAdmin { conditional_access: false, .. })
        ));
        assert_eq!(classify_google_oauth_error("invalid_request"), None);
    }

    #[test]
    fn microsoft_65001_depends_on_phase() {
        let d = "AADSTS65001: The user or administrator has not consented";
        assert!(matches!(
            classify_microsoft_oauth_error("invalid_grant", d, AuthPhase::Refresh),
            Some(AuthFailure::InvalidGrant { .. })
        ));
        assert!(matches!(
            classify_microsoft_oauth_error("invalid_grant", "AADSTS90094: admin", AuthPhase::Interactive),
            Some(AuthFailure::BlockedByAdmin { .. })
        ));
        assert!(matches!(
            classify_microsoft_oauth_error("invalid_grant", "AADSTS53003: CA", AuthPhase::Refresh),
            Some(AuthFailure::BlockedByAdmin { conditional_access: true, .. })
        ));
        assert!(matches!(
            classify_microsoft_oauth_error("unauthorized_client", "AADSTS700016: app", AuthPhase::Refresh),
            Some(AuthFailure::ClientInvalid { .. })
        ));
    }
}
