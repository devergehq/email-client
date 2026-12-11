//! Opaque identifiers. All are provider-assigned strings except
//! [`AccountId`], which Riffle assigns.

use std::fmt;

macro_rules! string_id {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, serde::Serialize, serde::Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(s: impl Into<String>) -> Self { Self(s.into()) }
            pub fn as_str(&self) -> &str { &self.0 }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
        }
        impl From<&str> for $name {
            fn from(s: &str) -> Self { Self(s.to_owned()) }
        }
        impl From<String> for $name {
            fn from(s: String) -> Self { Self(s) }
        }
    };
}

string_id!(
    /// Riffle's own id for a connected account (stable across re-auth).
    AccountId
);
string_id!(
    /// Provider thread id (Gmail `threadId`), unique within an account.
    ThreadId
);
string_id!(
    /// Provider message id (Gmail `id`), unique within an account.
    MessageId
);
string_id!(
    /// Provider label id (Gmail label id, e.g. `INBOX` or `Label_123`).
    LabelId
);
string_id!(
    /// Provider draft id, or a local id for agent drafts in the review queue.
    DraftId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_serialize_as_plain_strings() {
        let a = AccountId::new("acct-1");
        let json = serde_json_like(&a);
        assert_eq!(json, "\"acct-1\"");
    }

    // Minimal serializer check without a JSON dependency: round-trip
    // through serde's value-agnostic `into_deserializer`.
    fn serde_json_like(a: &AccountId) -> String {
        use serde::de::IntoDeserializer;
        let back: AccountId = serde::Deserialize::deserialize(
            IntoDeserializer::<serde::de::value::Error>::into_deserializer(a.0.clone()),
        )
        .unwrap();
        assert_eq!(&back, a);
        format!("\"{}\"", back.0)
    }
}
