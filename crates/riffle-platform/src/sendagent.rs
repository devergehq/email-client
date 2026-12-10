//! Keeps the `riffle-sendd` launch agent registered exactly while a Gmail scheduled send
//! exists (D85, REQ-PLT-25). The app calls [`reconcile`] whenever the scheduled-send queue
//! changes; `riffle-sendd` calls it after a run that emptied the queue.

use crate::{PlatformServices, Result, ServiceStatus};

pub fn reconcile(platform: &dyn PlatformServices, scheduled_gmail_sends: usize) -> Result<ServiceStatus> {
    let status = platform.send_agent_status()?;
    let registered = matches!(status, ServiceStatus::Enabled | ServiceStatus::RequiresApproval);
    match (scheduled_gmail_sends > 0, registered) {
        (true, false) => platform.register_send_agent(),
        (false, true) => platform.unregister_send_agent(),
        _ => Ok(status),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakePlatform;

    #[test]
    fn plt_25_agent_registered_only_while_a_scheduled_send_exists() {
        let p = FakePlatform::default();
        assert_eq!(reconcile(&p, 0).unwrap(), ServiceStatus::NotRegistered);
        assert!(!p.calls().iter().any(|c| c.contains("register")));
        assert_eq!(reconcile(&p, 1).unwrap(), ServiceStatus::Enabled);
        assert_eq!(reconcile(&p, 2).unwrap(), ServiceStatus::Enabled);
        assert_eq!(p.calls().iter().filter(|c| *c == "register_send_agent").count(), 1);
        // Queue empties: the agent is unregistered.
        assert_eq!(reconcile(&p, 0).unwrap(), ServiceStatus::NotRegistered);
        assert_eq!(p.calls().iter().filter(|c| *c == "unregister_send_agent").count(), 1);
    }
}
