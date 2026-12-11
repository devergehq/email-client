//! `MailClass` <-> the lower-case names used in data files and settings
//! (`critical`, `important`, `notification`, `marketing`; 08 `set_class`).

use riffle_core::MailClass;

pub fn parse(s: &str) -> Option<MailClass> {
    match s.trim().to_ascii_lowercase().as_str() {
        "critical" | "1" => Some(MailClass::Critical),
        "important" | "2" => Some(MailClass::Important),
        "notification" | "notifications" | "3" => Some(MailClass::Notification),
        "marketing" | "4" => Some(MailClass::Marketing),
        _ => None,
    }
}

pub fn name(c: MailClass) -> &'static str {
    c.ai_suffix()
}

pub mod opt {
    use riffle_core::MailClass;
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(c: &Option<MailClass>, s: S) -> Result<S::Ok, S::Error> {
        match c {
            Some(c) => s.serialize_str(super::name(*c)),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<MailClass>, D::Error> {
        let v: Option<String> = Option::deserialize(d)?;
        v.map(|s| super::parse(&s).ok_or_else(|| D::Error::custom(format!("unknown class {s:?}")))).transpose()
    }
}

pub mod one {
    use riffle_core::MailClass;
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(c: &MailClass, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(super::name(*c))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<MailClass, D::Error> {
        let s = String::deserialize(d)?;
        super::parse(&s).ok_or_else(|| D::Error::custom(format!("unknown class {s:?}")))
    }
}
