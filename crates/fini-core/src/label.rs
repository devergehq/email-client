//! The unified label model (14: `fini-provider` maps providers onto it).
//!
//! Gmail system labels, Fini's own `Fini/*` labels (03), agent `ai/*`
//! labels (08) and user labels.
//!
//! Fini's labels nest under one top-level `Fini` label (`Fini/Important`,
//! `Fini/Done`), so Gmail draws them as a tree. Up to 0.1.5 they were flat
//! lower-case names (`fini/class/important`, `fini/done`); [`canonical_name`]
//! maps those onto the current names, so a label read under either name is
//! the same [`Label`] until the account's labels are renamed (fini-gmail).

use crate::class::MailClass;
use std::borrow::Cow;
use std::fmt;

/// The top-level Gmail label every Fini label nests under (REQ-TRI-14).
pub const FINI_PARENT: &str = "Fini";

/// The prefix of Fini's labels up to 0.1.5 (`fini/class/important`).
pub const LEGACY_PREFIX: &str = "fini/";

/// The hidden state-record label (03 Limitations, 02 D6). Deliberately kept at
/// its original name: it is read by exact name, and older Fini builds on other
/// devices must keep finding it (fini-gmail `STATE_LABEL_NAME`).
pub const STATE_LABEL: &str = "fini/state";

/// Whether `name` is one of Fini's own labels, under either naming: the
/// `Fini` parent, `Fini/…`, or a legacy `fini/…`. Gmail label names are
/// case-insensitive, so the prefix is too.
pub fn is_fini_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(FINI_PARENT)
        || name.get(..LEGACY_PREFIX.len()).is_some_and(|p| p.eq_ignore_ascii_case(LEGACY_PREFIX))
}

/// The current name of a label: a legacy `fini/…` name becomes its `Fini/…`
/// name; every other name (including [`STATE_LABEL`]) is returned unchanged.
///
/// `fini/class/<c>` → `Fini/<C>`; any other `fini/a-b/c` → `Fini/A B/C`
/// (each path segment title-cased, hyphens read as spaces).
pub fn canonical_name(name: &str) -> Cow<'_, str> {
    let Some(rest) = name.strip_prefix(LEGACY_PREFIX) else { return Cow::Borrowed(name) };
    if name == STATE_LABEL {
        return Cow::Borrowed(name);
    }
    let rest = rest.strip_prefix("class/").unwrap_or(rest);
    let segs: Vec<String> = rest.split('/').map(title_segment).collect();
    Cow::Owned(format!("{FINI_PARENT}/{}", segs.join("/")))
}

fn title_segment(seg: &str) -> String {
    seg.split('-')
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Label {
    // Gmail system labels.
    Inbox,
    Starred,
    Unread,
    Important,
    Sent,
    Draft,
    Spam,
    Trash,
    /// `CATEGORY_*` (PROMOTIONS, UPDATES, SOCIAL, FORUMS, PERSONAL).
    Category(String),
    // Fini labels (03).
    Class(MailClass),
    Snoozed,
    Muted,
    Screener,
    ScreenedOut,
    State,
    /// Any `ai/...` label an agent may set (08, REQ-SEC-22).
    Ai(String),
    /// Any other user label, by display name.
    User(String),
}

impl Label {
    /// The provider-facing name (Gmail label name or system id).
    pub fn name(&self) -> String {
        match self {
            Label::Inbox => "INBOX".into(),
            Label::Starred => "STARRED".into(),
            Label::Unread => "UNREAD".into(),
            Label::Important => "IMPORTANT".into(),
            Label::Sent => "SENT".into(),
            Label::Draft => "DRAFT".into(),
            Label::Spam => "SPAM".into(),
            Label::Trash => "TRASH".into(),
            Label::Category(c) => format!("CATEGORY_{c}"),
            Label::Class(c) => c.label_name().into(),
            Label::Snoozed => "Fini/Snoozed".into(),
            Label::Muted => "Fini/Muted".into(),
            Label::Screener => "Fini/Screener".into(),
            Label::ScreenedOut => "Fini/Screened Out".into(),
            Label::State => STATE_LABEL.into(),
            Label::Ai(p) => format!("ai/{p}"),
            Label::User(n) => n.clone(),
        }
    }

    /// Parse a provider label name. A legacy `fini/…` name parses to the same
    /// label as its current `Fini/…` name ([`canonical_name`]).
    pub fn parse(name: &str) -> Label {
        let name = canonical_name(name);
        let name = name.as_ref();
        match name {
            "INBOX" => Label::Inbox,
            "STARRED" => Label::Starred,
            "UNREAD" => Label::Unread,
            "IMPORTANT" => Label::Important,
            "SENT" => Label::Sent,
            "DRAFT" => Label::Draft,
            "SPAM" => Label::Spam,
            "TRASH" => Label::Trash,
            "Fini/Snoozed" => Label::Snoozed,
            "Fini/Muted" => Label::Muted,
            "Fini/Screener" => Label::Screener,
            "Fini/Screened Out" => Label::ScreenedOut,
            STATE_LABEL => Label::State,
            _ => {
                if let Some(c) = name.strip_prefix("CATEGORY_") {
                    Label::Category(c.into())
                } else if let Some(c) = MailClass::from_label_name(name) {
                    Label::Class(c)
                } else if let Some(p) = name.strip_prefix("ai/") {
                    Label::Ai(p.into())
                } else {
                    Label::User(name.into())
                }
            }
        }
    }

    /// Fini's state labels, which are not written for Local-only accounts
    /// (03 REQ-TRI-47).
    pub fn is_fini_state(&self) -> bool {
        matches!(
            self,
            Label::Class(_) | Label::Snoozed | Label::Muted | Label::Screener | Label::ScreenedOut | Label::State
        )
    }

    /// Labels an agent's `set_labels` may add or remove (REQ-SEC-22).
    pub fn agent_settable(&self) -> bool {
        matches!(self, Label::Ai(_) | Label::Starred | Label::Unread)
    }
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_names_round_trip() {
        for l in [
            Label::Inbox,
            Label::Starred,
            Label::Category("PROMOTIONS".into()),
            Label::Class(MailClass::Critical),
            Label::Snoozed,
            Label::ScreenedOut,
            Label::Ai("class/marketing".into()),
            Label::User("Receipts".into()),
        ] {
            assert_eq!(Label::parse(&l.name()), l);
        }
        assert!(Label::Ai("x".into()).agent_settable());
    }

    #[test]
    fn legacy_names_parse_to_the_current_labels() {
        for (old, new) in [
            ("fini/class/critical", Label::Class(MailClass::Critical)),
            ("fini/class/important", Label::Class(MailClass::Important)),
            ("fini/class/notification", Label::Class(MailClass::Notification)),
            ("fini/class/marketing", Label::Class(MailClass::Marketing)),
            ("fini/snoozed", Label::Snoozed),
            ("fini/muted", Label::Muted),
            ("fini/screener", Label::Screener),
            ("fini/screened-out", Label::ScreenedOut),
            ("fini/state", Label::State),
            ("fini/done", Label::User("Fini/Done".into())),
            ("fini/receipts", Label::User("Fini/Receipts".into())),
        ] {
            assert_eq!(Label::parse(old), new, "{old}");
            assert_eq!(Label::parse(&new.name()), new, "{new}");
        }
        assert_eq!(Label::Class(MailClass::Important).name(), "Fini/Important");
        assert_eq!(Label::ScreenedOut.name(), "Fini/Screened Out");
        assert_eq!(canonical_name("Clients/Acme"), "Clients/Acme");
        assert_eq!(canonical_name("Fini/Important"), "Fini/Important");
        assert!(is_fini_name("fini/done") && is_fini_name("Fini/Done") && is_fini_name("Fini") && is_fini_name("FINI/x"));
        assert!(!is_fini_name("Finance/x") && !is_fini_name("ai/class/critical"));
        assert!(!Label::Inbox.agent_settable());
    }
}
