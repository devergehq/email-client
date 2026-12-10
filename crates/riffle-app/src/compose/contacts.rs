//! Recipient autocomplete (REQ-CMP-25): addresses from the headers of synced
//! mail in every account, ranked by how often and how recently the user sent
//! to them, then received from them.

use riffle_core::ids::AccountId;
use riffle_core::label::Label;
use riffle_core::mail::{Address, Message};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Contact {
    pub address: Address,
    pub sent: u32,
    pub last_sent_ms: i64,
    pub received: u32,
    pub last_received_ms: i64,
    /// Accounts whose mail mentions the contact, most-sent first.
    pub accounts: Vec<(AccountId, u32)>,
}

impl Contact {
    /// The account that knows this contact best (its colour is shown).
    pub fn account(&self) -> Option<&AccountId> {
        self.accounts.iter().max_by_key(|(_, n)| *n).map(|(a, _)| a)
    }
}

#[derive(Default, Debug)]
pub struct ContactBook {
    contacts: BTreeMap<String, Contact>,
}

impl ContactBook {
    /// `mine` tells whether an address is one of the user's.
    pub fn build<'a>(messages: impl Iterator<Item = &'a Message>, mine: impl Fn(&str) -> bool) -> ContactBook {
        let mut b = ContactBook::default();
        for m in messages {
            let sent = m.labels.contains(&Label::Sent) || mine(&m.from.email);
            if sent {
                for a in m.to.iter().chain(m.cc.iter()).filter(|a| !mine(&a.email)) {
                    let c = b.entry(a, &m.account_id, 2);
                    c.sent += 1;
                    c.last_sent_ms = c.last_sent_ms.max(m.date_ms);
                }
            } else if !m.from.email.is_empty() && !mine(&m.from.email) {
                let c = b.entry(&m.from, &m.account_id, 1);
                c.received += 1;
                c.last_received_ms = c.last_received_ms.max(m.date_ms);
            }
        }
        b
    }

    fn entry(&mut self, a: &Address, account: &AccountId, weight: u32) -> &mut Contact {
        let c = self.contacts.entry(a.email.to_ascii_lowercase()).or_insert_with(|| Contact { address: a.clone(), ..Default::default() });
        if c.address.name.is_none() {
            c.address.name = a.name.clone();
        }
        match c.accounts.iter_mut().find(|(x, _)| x == account) {
            Some((_, n)) => *n += weight,
            None => c.accounts.push((account.clone(), weight)),
        }
        c
    }

    /// Suggestions for what was typed: a word of the name or the address starts with it.
    pub fn suggest(&self, typed: &str, limit: usize) -> Vec<Contact> {
        let q = typed.trim().to_lowercase();
        if q.is_empty() {
            return vec![];
        }
        let mut v: Vec<&Contact> = self
            .contacts
            .values()
            .filter(|c| {
                c.address.email.to_lowercase().starts_with(&q)
                    || c.address.name.as_deref().is_some_and(|n| n.to_lowercase().split(|ch: char| !ch.is_alphanumeric()).any(|w| w.starts_with(&q)))
            })
            .collect();
        v.sort_by(|a, b| {
            (b.sent, b.last_sent_ms, b.received, b.last_received_ms).cmp(&(a.sent, a.last_sent_ms, a.received, a.last_received_ms))
        });
        v.into_iter().take(limit).cloned().collect()
    }
}
