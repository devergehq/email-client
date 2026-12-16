//! User rules (03 stage 2, 08 "Rules engine"): ordered, matched on account,
//! sender, recipients, any header, subject regex, attachments and the
//! DMARC/DKIM/SPF results, with an optional class and non-class actions.
//! Stored in the store; exported and imported as TOML (08 design table).

use crate::classname;
use crate::item::{AuthVerdict, MailItem};
use regex::{Regex, RegexBuilder};
use fini_core::MailClass;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleError(pub String);

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for RuleError {}

/// One condition of a rule. Every condition of a rule must hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Condition {
    /// The message belongs to this account id.
    Account { account: String },
    /// Sender address glob, e.g. `*@github.com` (case-insensitive).
    From { pattern: String },
    /// Any To/Cc recipient matches this glob (aliases).
    To { pattern: String },
    /// A header is present; with `contains` its value contains the text,
    /// with `regex` its value matches (case-insensitive).
    Header {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        contains: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        regex: Option<String>,
    },
    /// Subject matches this regex (case-insensitive).
    Subject { regex: String },
    /// The message has at least one attachment.
    HasAttachment,
    /// An attachment filename matches this regex (case-insensitive).
    AttachmentName { regex: String },
    /// An authentication mechanism (`dkim`, `dmarc`, `spf`) has this
    /// verdict (`pass`, `fail`, `none`).
    Auth { mechanism: String, verdict: String },
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Condition::Account { account } => write!(f, "account: {account}"),
            Condition::From { pattern } => write!(f, "from: {pattern}"),
            Condition::To { pattern } => write!(f, "to: {pattern}"),
            Condition::Header { name, contains: Some(c), .. } => write!(f, "{name} contains {c}"),
            Condition::Header { name, regex: Some(r), .. } => write!(f, "{name} ~ {r}"),
            Condition::Header { name, .. } => write!(f, "has {name}"),
            Condition::Subject { regex } => write!(f, "subject ~ {regex}"),
            Condition::HasAttachment => write!(f, "has attachment"),
            Condition::AttachmentName { regex } => write!(f, "attachment ~ {regex}"),
            Condition::Auth { mechanism, verdict } => write!(f, "{mechanism}={verdict}"),
        }
    }
}

/// Non-class actions a user rule may take (08: add a `Fini/` label,
/// done, star, mute, notify, stop).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum RuleAction {
    /// Add a label under `Fini/` (any other prefix is refused at compile). A
    /// legacy `fini/receipts` is accepted and written as `Fini/Receipts`.
    AddLabel { label: String },
    Done,
    Star,
    Mute,
    /// Post a notification for this message whatever its class's setting.
    Notify,
    /// Evaluate no later rules.
    Stop,
}

/// A user rule as stored and exported.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserRule {
    pub id: String,
    /// Display name; generated from the conditions when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub conditions: Vec<Condition>,
    #[serde(default, with = "classname::opt", skip_serializing_if = "Option::is_none")]
    pub class: Option<MailClass>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<RuleAction>,
    /// "Also applies to critical mail": off by default (03, D17).
    #[serde(default)]
    pub applies_to_critical: bool,
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

impl UserRule {
    /// A class rule with no actions.
    pub fn class_rule(id: &str, conditions: Vec<Condition>, class: MailClass) -> Self {
        UserRule { id: id.into(), name: None, conditions, class: Some(class), actions: vec![], applies_to_critical: false, enabled: true }
    }

    /// `from: *@github.com → Notifications`.
    pub fn display_name(&self) -> String {
        if let Some(n) = &self.name {
            return n.clone();
        }
        let conds: Vec<String> = self.conditions.iter().map(ToString::to_string).collect();
        let mut out = conds.join(", ");
        if let Some(c) = self.class {
            out.push_str(&format!(" → {}", c.short_name()));
        }
        for a in &self.actions {
            let s = match a {
                RuleAction::AddLabel { label } => format!("label {label}"),
                RuleAction::Done => "done".into(),
                RuleAction::Star => "star".into(),
                RuleAction::Mute => "mute".into(),
                RuleAction::Notify => "notify".into(),
                RuleAction::Stop => "stop".into(),
            };
            out.push_str(&format!(" → {s}"));
        }
        out
    }

    pub fn compile(&self) -> Result<CompiledRule, RuleError> {
        if self.conditions.is_empty() {
            return Err(RuleError(format!("rule {}: needs at least one condition", self.id)));
        }
        for a in &self.actions {
            if let RuleAction::AddLabel { label } = a {
                let under_fini = fini_core::label::is_fini_name(label) && !label.eq_ignore_ascii_case(fini_core::label::FINI_PARENT);
                if !under_fini || matches!(fini_core::Label::parse(label), fini_core::Label::Class(_) | fini_core::Label::State) {
                    return Err(RuleError(format!("rule {}: may only add Fini/ labels other than the class labels, got {label}", self.id)));
                }
            }
        }
        let conditions = self.conditions.iter().map(CompiledCondition::compile).collect::<Result<_, _>>()?;
        Ok(CompiledRule { rule: self.clone(), conditions })
    }
}

/// A rule set exported or imported as TOML.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleFile {
    #[serde(default, rename = "rule")]
    pub rules: Vec<UserRule>,
}

impl RuleFile {
    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("rules serialise")
    }
    pub fn from_toml(s: &str) -> Result<Self, RuleError> {
        toml::from_str(s).map_err(|e| RuleError(e.to_string()))
    }
}

pub(crate) fn ci_regex(pat: &str) -> Result<Regex, RuleError> {
    RegexBuilder::new(pat).case_insensitive(true).build().map_err(|e| RuleError(format!("bad pattern {pat:?}: {e}")))
}

/// Glob (`*` and `?`) to an anchored case-insensitive regex.
pub(crate) fn glob_regex(glob: &str) -> Result<Regex, RuleError> {
    let mut re = String::from("^");
    for ch in glob.trim().chars() {
        match ch {
            '*' => re.push_str(".*"),
            '?' => re.push('.'),
            c => re.push_str(&regex::escape(&c.to_string())),
        }
    }
    re.push('$');
    ci_regex(&re)
}

#[derive(Clone, Debug)]
pub(crate) enum CompiledCondition {
    Account(String),
    From(Regex),
    To(Regex),
    Header { name: String, contains: Option<String>, regex: Option<Regex> },
    Subject(Regex),
    HasAttachment,
    AttachmentName(Regex),
    Auth { mechanism: String, verdict: AuthVerdict },
}

impl CompiledCondition {
    fn compile(c: &Condition) -> Result<Self, RuleError> {
        Ok(match c {
            Condition::Account { account } => CompiledCondition::Account(account.clone()),
            Condition::From { pattern } => CompiledCondition::From(glob_regex(pattern)?),
            Condition::To { pattern } => CompiledCondition::To(glob_regex(pattern)?),
            Condition::Header { name, contains, regex } => CompiledCondition::Header {
                name: name.clone(),
                contains: contains.as_ref().map(|s| s.to_lowercase()),
                regex: regex.as_deref().map(ci_regex).transpose()?,
            },
            Condition::Subject { regex } => CompiledCondition::Subject(ci_regex(regex)?),
            Condition::HasAttachment => CompiledCondition::HasAttachment,
            Condition::AttachmentName { regex } => CompiledCondition::AttachmentName(ci_regex(regex)?),
            Condition::Auth { mechanism, verdict } => {
                let m = mechanism.to_ascii_lowercase();
                if !matches!(m.as_str(), "dkim" | "dmarc" | "spf") {
                    return Err(RuleError(format!("unknown auth mechanism {mechanism}")));
                }
                CompiledCondition::Auth { mechanism: m, verdict: AuthVerdict::parse(verdict) }
            }
        })
    }

    fn matches(&self, it: &MailItem) -> bool {
        match self {
            CompiledCondition::Account(a) => it.message.account_id.as_str() == a,
            CompiledCondition::From(re) => re.is_match(&it.from_email()),
            CompiledCondition::To(re) => it.recipients().any(|r| re.is_match(&r)),
            CompiledCondition::Header { name, contains, regex } => {
                // Every header of that name is considered, not only the first.
                it.headers.iter().filter(|(n, _)| n.eq_ignore_ascii_case(name)).any(|(_, v)| {
                    contains.as_ref().is_none_or(|c| v.to_lowercase().contains(c.as_str()))
                        && regex.as_ref().is_none_or(|r| r.is_match(v))
                })
            }
            CompiledCondition::Subject(re) => re.is_match(&it.message.subject),
            CompiledCondition::HasAttachment => !it.attachment_names.is_empty(),
            CompiledCondition::AttachmentName(re) => it.attachment_names.iter().any(|n| re.is_match(n)),
            CompiledCondition::Auth { mechanism, verdict } => {
                let actual = match mechanism.as_str() {
                    "dkim" => it.auth.dkim_verdict(),
                    "dmarc" => it.auth.dmarc,
                    _ => it.auth.spf,
                };
                actual == *verdict
            }
        }
    }
}

/// A rule with its patterns compiled once.
#[derive(Clone, Debug)]
pub struct CompiledRule {
    pub rule: UserRule,
    conditions: Vec<CompiledCondition>,
}

impl CompiledRule {
    pub fn matches(&self, it: &MailItem) -> bool {
        self.rule.enabled && self.conditions.iter().all(|c| c.matches(it))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fini_core::{Address, Message};

    #[test]
    fn display_and_toml_round_trip() {
        let r = UserRule::class_rule("r1", vec![Condition::From { pattern: "*@github.com".into() }], MailClass::Notification);
        assert_eq!(r.display_name(), "from: *@github.com → Notifications");
        let file = RuleFile { rules: vec![r.clone()] };
        let back = RuleFile::from_toml(&file.to_toml()).unwrap();
        assert_eq!(back.rules, vec![r]);
    }

    #[test]
    fn conditions_match() {
        let mut m = Message::fixture("a", "t", "acct");
        m.from = Address::new(None, "Notifications@GitHub.com");
        let it = MailItem::new(m).with_header("X-GitHub-Reason", "ci_activity");
        let r = UserRule::class_rule(
            "r",
            vec![
                Condition::From { pattern: "*@github.com".into() },
                Condition::Header { name: "x-github-reason".into(), contains: None, regex: Some("^ci_".into()) },
            ],
            MailClass::Notification,
        )
        .compile()
        .unwrap();
        assert!(r.matches(&it));
        let bad = UserRule { actions: vec![RuleAction::AddLabel { label: "INBOX".into() }], ..UserRule::class_rule("b", vec![Condition::HasAttachment], MailClass::Important) };
        assert!(bad.compile().is_err());
        let with = |label: &str| UserRule { actions: vec![RuleAction::AddLabel { label: label.into() }], ..UserRule::class_rule("b", vec![Condition::HasAttachment], MailClass::Important) };
        for ok in ["Fini/Receipts", "fini/receipts"] {
            assert!(with(ok).compile().is_ok(), "{ok}");
        }
        for refused in ["Fini/Important", "fini/class/important", "Fini", "fini/state", "Finance/x"] {
            assert!(with(refused).compile().is_err(), "{refused}");
        }
    }
}
