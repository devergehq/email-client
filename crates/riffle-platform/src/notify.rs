//! When Riffle asks for notification permission, and what Settings says about it (REQ-PLT-07).
//!
//! Posting and responses go through GPUI. GPUI only prompts lazily on the first `show()`, so
//! Riffle asks once, explicitly, when onboarding finishes after the first account is added:
//! never during sign-in, and never again for later accounts.

use crate::{NotificationStatus, PlatformServices, Result};

/// Persisted with the app's settings: whether the onboarding request has been made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NotificationOnboarding {
    requested: bool,
}

impl NotificationOnboarding {
    pub fn restore(requested: bool) -> Self {
        NotificationOnboarding { requested }
    }

    pub fn requested(&self) -> bool {
        self.requested
    }

    /// Onboarding finished with `account_count` accounts. Requests authorisation the first
    /// time there is at least one account; returns whether it did.
    pub fn onboarding_finished(
        &mut self,
        account_count: usize,
        platform: &dyn PlatformServices,
    ) -> Result<bool> {
        if self.requested || account_count == 0 {
            return Ok(false);
        }
        match platform.notification_status()? {
            // Not bundled: nothing can be posted, and asking would only log a warning.
            NotificationStatus::NotInAppBundle => return Ok(false),
            // Already decided (e.g. a reinstall): no prompt would appear anyway.
            NotificationStatus::Authorized
            | NotificationStatus::Denied
            | NotificationStatus::Provisional => {}
            NotificationStatus::NotDetermined => platform.request_notification_authorization()?,
        }
        self.requested = true;
        Ok(true)
    }
}

/// The permission line in Settings → Notifications.
pub fn settings_label(status: NotificationStatus) -> &'static str {
    match status {
        NotificationStatus::Authorized => "Allowed",
        NotificationStatus::Provisional => "Delivered quietly",
        NotificationStatus::NotDetermined => "Not yet asked",
        NotificationStatus::Denied => "Denied — open System Settings",
        NotificationStatus::NotInAppBundle => "Notifications need the installed Riffle app",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakePlatform;

    #[test]
    fn plt_07_prompt_only_when_onboarding_finishes_with_first_account() {
        let platform = FakePlatform::default();
        let mut onboarding = NotificationOnboarding::default();
        // Sign-in in progress, no account yet: no prompt.
        assert!(!onboarding.onboarding_finished(0, &platform).unwrap());
        assert_eq!(platform.state.lock().unwrap().authorization_requests, 0);
        // First account added: exactly one request.
        assert!(onboarding.onboarding_finished(1, &platform).unwrap());
        assert_eq!(platform.state.lock().unwrap().authorization_requests, 1);
        // Second account, and a restart with the persisted flag: no second prompt.
        assert!(!onboarding.onboarding_finished(2, &platform).unwrap());
        let mut restored = NotificationOnboarding::restore(onboarding.requested());
        assert!(!restored.onboarding_finished(3, &platform).unwrap());
        assert_eq!(platform.state.lock().unwrap().authorization_requests, 1);
    }

    #[test]
    fn plt_07_denied_status_reads_open_system_settings() {
        assert_eq!(settings_label(NotificationStatus::Denied), "Denied — open System Settings");
        let platform = FakePlatform::default();
        platform.state.lock().unwrap().notification = NotificationStatus::Denied;
        let mut onboarding = NotificationOnboarding::default();
        onboarding.onboarding_finished(1, &platform).unwrap();
        assert_eq!(platform.state.lock().unwrap().authorization_requests, 0);
        assert_eq!(settings_label(platform.notification_status().unwrap()), "Denied — open System Settings");
    }

    /// The real macOS implementation, run from `cargo test` (no app bundle): Settings shows the
    /// "installed Riffle app" message, and onboarding does not ask.
    #[cfg(target_os = "macos")]
    #[test]
    fn plt_07_dev_binary_shows_installed_app_message() {
        let platform = crate::host();
        let status = platform.notification_status().unwrap();
        assert_eq!(status, NotificationStatus::NotInAppBundle);
        assert_eq!(settings_label(status), "Notifications need the installed Riffle app");
        let mut onboarding = NotificationOnboarding::default();
        assert!(!onboarding.onboarding_finished(1, platform.as_ref()).unwrap());
    }
}
