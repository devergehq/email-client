//! Fixture builders shared by riffle-rules integration tests.
#![allow(dead_code)]

use riffle_core::{Address, Label, Message};
use riffle_rules::{AuthResults, AuthVerdict, DkimSignature, MailItem};
use std::sync::atomic::{AtomicUsize, Ordering};

static N: AtomicUsize = AtomicUsize::new(0);

pub const NOW: i64 = 1_800_000_000_000;
pub const DAY: i64 = 24 * 60 * 60 * 1000;

/// A fresh inbox message on account `acct` (no UNREAD/IMPORTANT noise
/// beyond INBOX + UNREAD).
pub fn mail(from_name: &str, from_email: &str, subject: &str) -> MailItem {
    let n = N.fetch_add(1, Ordering::Relaxed);
    let mut m = Message::fixture(&format!("m{n}"), &format!("t{n}"), "acct");
    m.from = Address::new((!from_name.is_empty()).then_some(from_name), from_email);
    m.subject = subject.to_owned();
    m.date_ms = NOW - (n as i64 % 1000) * 60_000;
    MailItem::new(m)
}

pub trait Fx: Sized {
    fn h(self, name: &str, value: &str) -> Self;
    fn body(self, text: &str) -> Self;
    fn attach(self, name: &str) -> Self;
    /// A passing DKIM signature from `domain`, DMARC pass.
    fn dkim(self, domain: &str) -> Self;
    fn dmarc_fail(self) -> Self;
    fn label(self, l: Label) -> Self;
    fn cat(self, c: &str) -> Self;
    fn account(self, a: &str) -> Self;
    fn date(self, ms: i64) -> Self;
    fn to(self, addr: &str) -> Self;
}

impl Fx for MailItem {
    fn h(self, name: &str, value: &str) -> Self {
        self.with_header(name, value)
    }
    fn body(mut self, text: &str) -> Self {
        self.body_text = text.into();
        self
    }
    fn attach(mut self, name: &str) -> Self {
        self.attachment_names.push(name.into());
        self
    }
    fn dkim(mut self, domain: &str) -> Self {
        self.auth = AuthResults::dkim_pass(domain);
        self
    }
    fn dmarc_fail(mut self) -> Self {
        self.auth.dmarc = AuthVerdict::Fail;
        self.auth.dkim.iter_mut().for_each(|s: &mut DkimSignature| s.pass = false);
        self
    }
    fn label(mut self, l: Label) -> Self {
        self.message.labels.insert(l);
        self
    }
    fn cat(self, c: &str) -> Self {
        self.label(Label::Category(c.into()))
    }
    fn account(mut self, a: &str) -> Self {
        self.message.account_id = a.into();
        self
    }
    fn date(mut self, ms: i64) -> Self {
        self.message.date_ms = ms;
        self
    }
    fn to(mut self, addr: &str) -> Self {
        self.message.to = vec![Address::new(None, addr)];
        self
    }
}
