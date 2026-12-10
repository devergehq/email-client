//! A reply's default From (02 "Aliases and send-as", REQ-PRV-24).

use crate::model::{MessageMeta, SendAsAlias};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplyFrom {
    pub email: String,
    pub display_name: Option<String>,
    pub signature_html: Option<String>,
}

/// The alias the original was addressed to, if it is a verified alias of the receiving
/// account; otherwise the account's primary address. Addresses compare case-insensitively.
///
/// Recipients are checked in this order: `Delivered-To`, then `To`, then `Cc`.
pub fn default_reply_from(original: &MessageMeta, aliases: &[SendAsAlias], primary: &str) -> ReplyFrom {
    let usable = |email: &str| {
        aliases
            .iter()
            .find(|a| (a.verified || a.is_primary) && a.email.eq_ignore_ascii_case(email))
    };
    let candidates = original
        .delivered_to
        .iter()
        .map(String::as_str)
        .chain(original.to.iter().map(|a| a.email.as_str()))
        .chain(original.cc.iter().map(|a| a.email.as_str()));
    for c in candidates {
        if let Some(a) = usable(c) {
            return ReplyFrom {
                email: a.email.clone(),
                display_name: a.display_name.clone(),
                signature_html: a.signature_html.clone(),
            };
        }
    }
    let p = aliases.iter().find(|a| a.email.eq_ignore_ascii_case(primary));
    ReplyFrom {
        email: primary.to_string(),
        display_name: p.and_then(|a| a.display_name.clone()),
        signature_html: p.and_then(|a| a.signature_html.clone()),
    }
}
