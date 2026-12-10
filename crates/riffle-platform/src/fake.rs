//! A recording [`PlatformServices`] for tests in this and other crates. It keeps state the way
//! the OS would (badge label, service registrations, notification status) and logs every call.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use riffle_core::secret::MemorySecretStore;
use crate::{
    ActivityGuard, IpcListener, IpcStream, NotificationStatus, PlatformError, PlatformServices,
    PowerState, Result, SecretStore, ServiceStatus, StatusCounts,
};

#[derive(Debug)]
pub struct FakeState {
    pub calls: Vec<String>,
    pub badge: Option<String>,
    pub login_item: ServiceStatus,
    pub send_agent: ServiceStatus,
    pub notification: NotificationStatus,
    pub authorization_requests: u32,
    pub launched_as_login_item: bool,
}

pub struct FakePlatform {
    pub state: Mutex<FakeState>,
    secrets: Arc<MemorySecretStore>,
}

impl Default for FakePlatform {
    fn default() -> Self {
        FakePlatform {
            state: Mutex::new(FakeState {
                calls: Vec::new(),
                badge: None,
                login_item: ServiceStatus::NotRegistered,
                send_agent: ServiceStatus::NotRegistered,
                notification: NotificationStatus::NotDetermined,
                authorization_requests: 0,
                launched_as_login_item: false,
            }),
            secrets: Arc::new(MemorySecretStore::default()),
        }
    }
}

impl FakePlatform {
    fn log(&self, call: &str) -> std::sync::MutexGuard<'_, FakeState> {
        let mut s = self.state.lock().unwrap();
        s.calls.push(call.to_string());
        s
    }

    pub fn calls(&self) -> Vec<String> {
        self.state.lock().unwrap().calls.clone()
    }
}

impl PlatformServices for FakePlatform {
    fn secret_store(&self) -> Result<Arc<dyn SecretStore>> {
        drop(self.log("secret_store"));
        Ok(self.secrets.clone())
    }
    fn set_badge_label(&self, label: Option<&str>) -> Result<()> {
        self.log("set_badge_label").badge = label.map(str::to_string);
        Ok(())
    }
    fn set_status_item(&self, _: Option<StatusCounts>) -> Result<()> {
        drop(self.log("set_status_item"));
        Ok(())
    }
    fn login_item_status(&self) -> Result<ServiceStatus> {
        Ok(self.log("login_item_status").login_item)
    }
    fn set_login_item_enabled(&self, enabled: bool) -> Result<ServiceStatus> {
        let mut s = self.log("set_login_item_enabled");
        s.login_item = if enabled { ServiceStatus::Enabled } else { ServiceStatus::NotRegistered };
        Ok(s.login_item)
    }
    fn launched_as_login_item(&self) -> bool {
        self.state.lock().unwrap().launched_as_login_item
    }
    fn send_agent_status(&self) -> Result<ServiceStatus> {
        Ok(self.log("send_agent_status").send_agent)
    }
    fn register_send_agent(&self) -> Result<ServiceStatus> {
        let mut s = self.log("register_send_agent");
        s.send_agent = ServiceStatus::Enabled;
        Ok(s.send_agent)
    }
    fn unregister_send_agent(&self) -> Result<ServiceStatus> {
        let mut s = self.log("unregister_send_agent");
        s.send_agent = ServiceStatus::NotRegistered;
        Ok(s.send_agent)
    }
    fn default_mail_handler(&self) -> Result<Option<PathBuf>> {
        drop(self.log("default_mail_handler"));
        Ok(None)
    }
    fn make_default_mail_handler(&self) -> Result<()> {
        drop(self.log("make_default_mail_handler"));
        Ok(())
    }
    fn power_state(&self) -> Result<PowerState> {
        drop(self.log("power_state"));
        Ok(PowerState { on_battery: false, low_power_mode: false, thermal_state: 0 })
    }
    fn begin_activity(&self, _: &str) -> Result<ActivityGuard> {
        drop(self.log("begin_activity"));
        Ok(ActivityGuard::new(Box::new(())))
    }
    fn check_spelling(&self, _: &str) -> Result<Vec<Range<usize>>> {
        drop(self.log("check_spelling"));
        Ok(Vec::new())
    }
    fn notification_status(&self) -> Result<NotificationStatus> {
        Ok(self.log("notification_status").notification)
    }
    fn request_notification_authorization(&self) -> Result<()> {
        let mut s = self.log("request_notification_authorization");
        s.authorization_requests += 1;
        Ok(())
    }
    fn ipc_listen(&self, _: &Path) -> Result<Box<dyn IpcListener>> {
        drop(self.log("ipc_listen"));
        Err(PlatformError::Unsupported("fake IPC"))
    }
    fn ipc_connect(&self, _: &Path) -> Result<Box<dyn IpcStream>> {
        drop(self.log("ipc_connect"));
        Err(PlatformError::Unsupported("fake IPC"))
    }
}
