//! Account colours and ordering (02 "Account colours and ordering", REQ-PRV-26, REQ-PRV-27).
//!
//! The registry is the model Settings → Accounts, the sidebar, the account switcher and the
//! `⌘1`…`⌘9` filters read. It serialises so it survives relaunch.

use crate::model::{AccountId, ProviderKind};
use serde::{Deserialize, Serialize};

/// The eight account colour tokens from `13-appearance.md`, numbered 1..=8.
pub const ACCOUNT_PALETTE: [&str; 8] = [
    "account.1", "account.2", "account.3", "account.4", "account.5", "account.6", "account.7", "account.8",
];

/// A palette index, 1-based as the spec counts it ("palette colour 3").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PaletteColour(u8);

impl PaletteColour {
    pub fn new(n: u8) -> Option<Self> {
        (1..=8).contains(&n).then_some(Self(n))
    }
    pub fn number(self) -> u8 {
        self.0
    }
    pub fn token(self) -> &'static str {
        ACCOUNT_PALETTE[(self.0 - 1) as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountEntry {
    pub id: AccountId,
    pub kind: ProviderKind,
    pub primary_address: String,
    pub display_name: String,
    pub colour: PaletteColour,
}

/// Ordered accounts: index 0 is position 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountRegistry {
    accounts: Vec<AccountEntry>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RegistryError {
    #[error("unknown account {0}")]
    Unknown(AccountId),
    #[error("position {0} out of range")]
    BadPosition(usize),
}

impl AccountRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an account at the end, with the first palette colour no account uses
    /// (wrapping to colour 1 when all eight are taken).
    pub fn add(
        &mut self,
        id: AccountId,
        kind: ProviderKind,
        primary_address: impl Into<String>,
        display_name: impl Into<String>,
    ) -> &AccountEntry {
        let colour = (1..=8u8)
            .map(|n| PaletteColour(n))
            .find(|c| !self.accounts.iter().any(|a| a.colour == *c))
            .unwrap_or(PaletteColour(1));
        self.accounts.push(AccountEntry {
            id,
            kind,
            primary_address: primary_address.into(),
            display_name: display_name.into(),
            colour,
        });
        self.accounts.last().expect("just pushed")
    }

    pub fn remove(&mut self, id: &AccountId) -> Result<AccountEntry, RegistryError> {
        let i = self.index_of(id)?;
        Ok(self.accounts.remove(i))
    }

    pub fn set_colour(&mut self, id: &AccountId, colour: PaletteColour) -> Result<(), RegistryError> {
        let i = self.index_of(id)?;
        self.accounts[i].colour = colour;
        Ok(())
    }

    pub fn get(&self, id: &AccountId) -> Option<&AccountEntry> {
        self.accounts.iter().find(|a| &a.id == id)
    }

    /// Moves `id` to 1-based `position` (the Settings drag).
    pub fn move_to(&mut self, id: &AccountId, position: usize) -> Result<(), RegistryError> {
        if position == 0 || position > self.accounts.len() {
            return Err(RegistryError::BadPosition(position));
        }
        let i = self.index_of(id)?;
        let entry = self.accounts.remove(i);
        self.accounts.insert(position - 1, entry);
        Ok(())
    }

    /// 1-based position of an account.
    pub fn position(&self, id: &AccountId) -> Option<usize> {
        self.accounts.iter().position(|a| &a.id == id).map(|i| i + 1)
    }

    /// Sidebar and account-switcher order.
    pub fn ordered(&self) -> &[AccountEntry] {
        &self.accounts
    }

    /// The account `⌘<n>` filters to (n in 1..=9), decisions.md D23.
    pub fn shortcut_account(&self, n: u8) -> Option<&AccountEntry> {
        if !(1..=9).contains(&n) {
            return None;
        }
        self.accounts.get((n - 1) as usize)
    }

    /// The account a new compose window defaults to: position 1.
    pub fn default_compose_account(&self) -> Option<&AccountEntry> {
        self.accounts.first()
    }

    /// The default From address for a new message.
    pub fn default_from_address(&self) -> Option<&str> {
        self.default_compose_account().map(|a| a.primary_address.as_str())
    }

    /// Persisted form (settings `accounts[]`, in position order).
    pub fn to_json(&self) -> String {
        let rows: Vec<StoredAccount> = self
            .accounts
            .iter()
            .map(|a| StoredAccount {
                id: a.id.0.clone(),
                kind: kind_str(a.kind).into(),
                primary_address: a.primary_address.clone(),
                display_name: a.display_name.clone(),
                colour: a.colour.0,
            })
            .collect();
        serde_json::to_string(&rows).expect("registry serialises")
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        let rows: Vec<StoredAccount> = serde_json::from_str(s)?;
        let accounts = rows
            .into_iter()
            .map(|r| AccountEntry {
                id: AccountId::new(r.id),
                kind: parse_kind(&r.kind),
                primary_address: r.primary_address,
                display_name: r.display_name,
                colour: PaletteColour::new(r.colour).unwrap_or(PaletteColour(1)),
            })
            .collect();
        Ok(Self { accounts })
    }

    fn index_of(&self, id: &AccountId) -> Result<usize, RegistryError> {
        self.accounts
            .iter()
            .position(|a| &a.id == id)
            .ok_or_else(|| RegistryError::Unknown(id.clone()))
    }
}

#[derive(Serialize, Deserialize)]
struct StoredAccount {
    id: String,
    kind: String,
    primary_address: String,
    display_name: String,
    colour: u8,
}

fn kind_str(k: ProviderKind) -> &'static str {
    match k {
        ProviderKind::Gmail => "gmail",
        ProviderKind::Microsoft => "microsoft",
        ProviderKind::Imap => "imap",
        ProviderKind::Jmap => "jmap",
    }
}

fn parse_kind(s: &str) -> ProviderKind {
    match s {
        "microsoft" => ProviderKind::Microsoft,
        "imap" => ProviderKind::Imap,
        "jmap" => ProviderKind::Jmap,
        _ => ProviderKind::Gmail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three() -> (AccountRegistry, [AccountId; 3]) {
        let mut r = AccountRegistry::new();
        let ids = [AccountId::new("a"), AccountId::new("b"), AccountId::new("c")];
        r.add(ids[0].clone(), ProviderKind::Gmail, "a@example.com", "A");
        r.add(ids[1].clone(), ProviderKind::Gmail, "b@example.org", "B");
        r.add(ids[2].clone(), ProviderKind::Gmail, "c@example.net", "C");
        (r, ids)
    }

    #[test]
    fn prv_26_third_account_gets_colour_3_and_change_survives_relaunch() {
        let (mut r, ids) = three();
        assert_eq!(r.get(&ids[2]).unwrap().colour.number(), 3);
        r.set_colour(&ids[2], PaletteColour::new(6).unwrap()).unwrap();
        assert_eq!(r.get(&ids[2]).unwrap().colour.token(), "account.6");
        // relaunch: persist and reload
        let reloaded = AccountRegistry::from_json(&r.to_json()).unwrap();
        assert_eq!(reloaded.get(&ids[2]).unwrap().colour.number(), 6);
        // a new account takes the first colour no one uses (3 is free again)
        let mut r2 = reloaded;
        r2.add(AccountId::new("d"), ProviderKind::Gmail, "d@example.com", "D");
        assert_eq!(r2.get(&AccountId::new("d")).unwrap().colour.number(), 3);
    }

    #[test]
    fn prv_27_drag_b_above_a_changes_cmd1_and_default_from() {
        let (mut r, ids) = three();
        assert_eq!(r.shortcut_account(1).unwrap().id, ids[0]);
        r.move_to(&ids[1], 1).unwrap();
        assert_eq!(r.shortcut_account(1).unwrap().id, ids[1]);
        assert_eq!(r.shortcut_account(2).unwrap().id, ids[0]);
        assert_eq!(r.default_from_address(), Some("b@example.org"));
        let order: Vec<_> = r.ordered().iter().map(|a| a.id.0.as_str()).collect();
        assert_eq!(order, ["b", "a", "c"]);
        assert!(r.shortcut_account(10).is_none());
    }
}
