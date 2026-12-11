//! The unified label model (14: `riffle-provider` maps providers onto it).
//!
//! Gmail system labels, Riffle's own `riffle/*` labels (03), agent `ai/*`
//! labels (08) and user labels.

use crate::class::MailClass;
use std::fmt;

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
    // Riffle labels (03).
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
            Label::Snoozed => "riffle/snoozed".into(),
            Label::Muted => "riffle/muted".into(),
            Label::Screener => "riffle/screener".into(),
            Label::ScreenedOut => "riffle/screened-out".into(),
            Label::State => "riffle/state".into(),
            Label::Ai(p) => format!("ai/{p}"),
            Label::User(n) => n.clone(),
        }
    }

    /// Parse a provider label name.
    pub fn parse(name: &str) -> Label {
        match name {
            "INBOX" => Label::Inbox,
            "STARRED" => Label::Starred,
            "UNREAD" => Label::Unread,
            "IMPORTANT" => Label::Important,
            "SENT" => Label::Sent,
            "DRAFT" => Label::Draft,
            "SPAM" => Label::Spam,
            "TRASH" => Label::Trash,
            "riffle/snoozed" => Label::Snoozed,
            "riffle/muted" => Label::Muted,
            "riffle/screener" => Label::Screener,
            "riffle/screened-out" => Label::ScreenedOut,
            "riffle/state" => Label::State,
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

    /// `riffle/*` labels, which are not written for Local-only accounts
    /// (03 REQ-TRI-47).
    pub fn is_riffle_state(&self) -> bool {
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
        assert!(!Label::Inbox.agent_settable());
    }
}
