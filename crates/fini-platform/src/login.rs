//! "Open at login" (REQ-PLT-11): the toggle always reflects the real `SMAppService` status.

use crate::{PlatformServices, Result, ServiceStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginToggle {
    On,
    Off,
    /// Registered but waiting for the user in System Settings → General → Login Items.
    RequiresApproval,
}

impl LoginToggle {
    pub fn from_status(status: ServiceStatus) -> Self {
        match status {
            ServiceStatus::Enabled => LoginToggle::On,
            ServiceStatus::RequiresApproval => LoginToggle::RequiresApproval,
            ServiceStatus::NotRegistered | ServiceStatus::NotFound => LoginToggle::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LoginToggle::On => "On",
            LoginToggle::Off => "Off",
            LoginToggle::RequiresApproval => "Requires approval in System Settings",
        }
    }
}

/// Reads the toggle on every activation of Settings (never a cached value).
pub fn current_toggle(platform: &dyn PlatformServices) -> Result<LoginToggle> {
    platform.login_item_status().map(LoginToggle::from_status)
}

/// The user flipped the toggle; returns the state the OS reports afterwards.
pub fn set_toggle(platform: &dyn PlatformServices, on: bool) -> Result<LoginToggle> {
    platform.set_login_item_enabled(on).map(LoginToggle::from_status)
}

/// How the app starts: hidden with no window when the login item launched it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchMode {
    Hidden,
    Normal,
}

pub fn launch_mode(platform: &dyn PlatformServices) -> LaunchMode {
    if platform.launched_as_login_item() {
        LaunchMode::Hidden
    } else {
        LaunchMode::Normal
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakePlatform;

    #[test]
    fn plt_11_toggle_reflects_real_service_status_including_approval() {
        let platform = FakePlatform::default();
        assert_eq!(set_toggle(&platform, true).unwrap(), LoginToggle::On);
        // The user turns it off in System Settings: the next activation reads Off.
        platform.state.lock().unwrap().login_item = ServiceStatus::NotRegistered;
        assert_eq!(current_toggle(&platform).unwrap(), LoginToggle::Off);
        platform.state.lock().unwrap().login_item = ServiceStatus::RequiresApproval;
        assert_eq!(current_toggle(&platform).unwrap(), LoginToggle::RequiresApproval);
        assert_eq!(LoginToggle::RequiresApproval.label(), "Requires approval in System Settings");
    }

    #[test]
    fn plt_11_login_launch_is_hidden() {
        let platform = FakePlatform::default();
        assert_eq!(launch_mode(&platform), LaunchMode::Normal);
        platform.state.lock().unwrap().launched_as_login_item = true;
        assert_eq!(launch_mode(&platform), LaunchMode::Hidden);
    }

    /// The real `SMAppService.mainApp` answers from a test binary without crashing.
    #[cfg(target_os = "macos")]
    #[test]
    fn plt_11_macos_main_app_service_reports_a_status() {
        let platform = crate::host();
        let toggle = current_toggle(platform.as_ref()).unwrap();
        assert_ne!(toggle, LoginToggle::On, "a test binary is never a registered login item");
        assert!(!platform.launched_as_login_item());
    }
}
