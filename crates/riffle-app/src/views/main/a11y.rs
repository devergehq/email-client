//! Accessibility labels (REQ-PLT-05) and small helper views.

use crate::state::mailbox::Mailbox;
use gpui::prelude::*;
use gpui::{div, Context, Window};
use riffle_core::ids::ThreadId;

/// A message-list row's label: "<sender>, <subject>, <account>, <class>, unread".
pub fn row_label(mb: &Mailbox, t: &ThreadId) -> String {
    let msg = mb.latest(t);
    let sender = msg.map(|m| m.from.name.clone().unwrap_or_else(|| m.from.email.clone())).unwrap_or_default();
    let subject = mb.thread(t).map(|t| t.subject.clone()).unwrap_or_default();
    let account = mb.thread(t).and_then(|th| mb.account(&th.account_id)).map(|a| a.short_label.clone()).unwrap_or_default();
    let class = mb.display_class(t).short_name();
    let mut parts = vec![sender, subject, account, class.to_string()];
    if mb.is_unread(t) {
        parts.push("unread".into());
    }
    parts.join(", ")
}

/// A plain-text tooltip (the account address on a short label, REQ-APP-08).
pub struct Tooltip(pub String);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.0.clone())
    }
}
