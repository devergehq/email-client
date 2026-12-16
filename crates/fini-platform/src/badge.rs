//! The Dock badge (REQ-PLT-08): unread mail in the classes chosen in Settings (default
//! Critical + Important), cleared at zero, pushed to the OS on every change.

use std::sync::Arc;

use crate::{PlatformServices, Result};

/// The four classes of 03 (`Fini/<class>` labels).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MailClass {
    Critical,
    Important,
    Notification,
    Marketing,
}

/// Unread counts per class across every account (the unified inbox).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UnreadCounts {
    pub critical: u32,
    pub important: u32,
    pub notification: u32,
    pub marketing: u32,
}

impl UnreadCounts {
    pub fn get(&self, class: MailClass) -> u32 {
        match class {
            MailClass::Critical => self.critical,
            MailClass::Important => self.important,
            MailClass::Notification => self.notification,
            MailClass::Marketing => self.marketing,
        }
    }
}

/// Where the label goes: the platform's Dock tile, or a recorder in tests.
pub type BadgeSink = Box<dyn FnMut(Option<&str>) -> Result<()> + Send>;

pub struct BadgeController {
    classes: Vec<MailClass>,
    shown: Option<String>,
    sink: BadgeSink,
}

impl BadgeController {
    pub const DEFAULT_CLASSES: [MailClass; 2] = [MailClass::Critical, MailClass::Important];

    pub fn new(classes: &[MailClass], sink: BadgeSink) -> Self {
        BadgeController { classes: classes.to_vec(), shown: None, sink }
    }

    /// A controller writing to `NSApp.dockTile.badgeLabel` (taskbar overlay on Windows).
    pub fn for_platform(classes: &[MailClass], platform: Arc<dyn PlatformServices>) -> Self {
        Self::new(classes, Box::new(move |label| platform.set_badge_label(label)))
    }

    /// Settings changed the badge classes.
    pub fn set_classes(&mut self, classes: &[MailClass], counts: UnreadCounts) -> Result<()> {
        self.classes = classes.to_vec();
        self.update(counts)
    }

    pub fn label_for(&self, counts: UnreadCounts) -> Option<String> {
        let n: u32 = self.classes.iter().map(|c| counts.get(*c)).sum();
        (n > 0).then(|| n.to_string())
    }

    /// Called by the store's change feed on every unread-count change. Writes to the OS only
    /// when the label differs from what is shown.
    pub fn update(&mut self, counts: UnreadCounts) -> Result<()> {
        let label = self.label_for(counts);
        if label != self.shown {
            (self.sink)(label.as_deref())?;
            self.shown = label;
        }
        Ok(())
    }

    pub fn shown(&self) -> Option<&str> {
        self.shown.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    fn recorder() -> (Arc<Mutex<Vec<(Option<String>, Instant)>>>, BadgeSink) {
        let log = Arc::new(Mutex::new(Vec::new()));
        let l2 = log.clone();
        (log, Box::new(move |label| {
            l2.lock().unwrap().push((label.map(str::to_string), Instant::now()));
            Ok(())
        }))
    }

    #[test]
    fn plt_08_three_new_important_messages_show_badge_3() {
        let (log, sink) = recorder();
        let mut badge = BadgeController::new(&BadgeController::DEFAULT_CLASSES, sink);
        badge.update(UnreadCounts::default()).unwrap();
        assert!(log.lock().unwrap().is_empty(), "nothing to clear at start");
        let changed = Instant::now();
        badge.update(UnreadCounts { important: 3, notification: 9, ..Default::default() }).unwrap();
        let log = log.lock().unwrap();
        assert_eq!(log.last().unwrap().0.as_deref(), Some("3"));
        assert!(log.last().unwrap().1.duration_since(changed) < Duration::from_secs(1));
    }

    #[test]
    fn plt_08_marking_last_unread_critical_read_clears_badge() {
        let (log, sink) = recorder();
        let mut badge = BadgeController::new(&BadgeController::DEFAULT_CLASSES, sink);
        badge.update(UnreadCounts { critical: 1, marketing: 4, ..Default::default() }).unwrap();
        assert_eq!(badge.shown(), Some("1"));
        let changed = Instant::now();
        badge.update(UnreadCounts { critical: 0, marketing: 4, ..Default::default() }).unwrap();
        let log = log.lock().unwrap();
        assert_eq!(log.last().unwrap().0, None, "badge cleared at zero");
        assert!(log.last().unwrap().1.duration_since(changed) < Duration::from_secs(1));
        assert_eq!(log.len(), 2);
    }

    #[test]
    fn plt_08_badge_classes_follow_settings() {
        let (_log, sink) = recorder();
        let mut badge = BadgeController::new(&BadgeController::DEFAULT_CLASSES, sink);
        let counts = UnreadCounts { critical: 1, important: 2, notification: 5, marketing: 7 };
        badge.update(counts).unwrap();
        assert_eq!(badge.shown(), Some("3"));
        badge.set_classes(&[MailClass::Critical], counts).unwrap();
        assert_eq!(badge.shown(), Some("1"));
    }
}
