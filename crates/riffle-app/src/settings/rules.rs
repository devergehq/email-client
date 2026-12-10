//! The Rules editor sheet (Settings › Inbox & Triage › Rules…) and its
//! Preview button (REQ-AGT-25): before a rule is saved, Preview dry-runs it
//! with `riffle_rules::Pipeline::dry_run` against the last 30 days of cached
//! mail and lists what would match and what would change. Nothing is written.

use super::Settings;
use riffle_core::MailClass;
use riffle_rules::{ClassifyContext, Condition, DryRunReport, MailItem, Pipeline, RuleError, UserRule};

/// What the sheet's condition row offers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Sender,
    Domain,
    Header,
    Subject,
    Keyword,
}

/// The sheet's form: one condition and a class, as a person fills it in.
#[derive(Clone, PartialEq, Debug)]
pub struct RuleDraft {
    pub field: Field,
    /// The header name, for `Field::Header` ("List-Id").
    pub header: String,
    /// The text the field contains.
    pub value: String,
    pub class: MailClass,
}

fn regex_escape(s: &str) -> String {
    s.chars().fold(String::new(), |mut o, c| {
        if "\\.+*?()|[]{}^$#&-~".contains(c) {
            o.push('\\');
        }
        o.push(c);
        o
    })
}

impl RuleDraft {
    /// The rule Save would store.
    pub fn to_rule(&self, id: &str) -> Result<UserRule, RuleError> {
        let v = self.value.trim();
        if v.is_empty() {
            return Err(RuleError("the condition needs a value".into()));
        }
        let cond = match self.field {
            Field::Sender => Condition::From { pattern: if v.contains('@') { v.into() } else { format!("*{v}*") } },
            Field::Domain => Condition::From { pattern: format!("*@{}", v.trim_start_matches('@')) },
            Field::Header => Condition::Header { name: self.header.trim().into(), contains: Some(v.into()), regex: None },
            Field::Subject => Condition::Subject { regex: regex_escape(v) },
            Field::Keyword => Condition::Subject { regex: format!(r"\b{}\b", regex_escape(v)) },
        };
        let r = UserRule::class_rule(id, vec![cond], self.class);
        r.compile()?;
        Ok(r)
    }
}

/// One row of the Preview list.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PreviewRow {
    pub subject: String,
    pub from: String,
    /// The message's class now, as 03 names it ("Important"), or "—".
    pub current: String,
    /// The class the rule would give it.
    pub new: String,
    pub changes: bool,
}

/// The Preview result: rows, newest first, plus the summary line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Preview {
    pub rows: Vec<PreviewRow>,
    pub summary: String,
}

pub fn class_title(c: MailClass) -> &'static str {
    match c {
        MailClass::Critical => "Critical",
        MailClass::Important => "Important",
        MailClass::Notification => "Notifications",
        MailClass::Marketing => "Marketing",
    }
}

impl From<&DryRunReport> for Preview {
    fn from(r: &DryRunReport) -> Self {
        let rows: Vec<PreviewRow> = r
            .hits
            .iter()
            .map(|h| PreviewRow {
                subject: h.subject.clone(),
                from: h.from.clone(),
                current: h.current_class.map(class_title).unwrap_or("—").into(),
                new: class_title(h.new_class).into(),
                changes: h.class_changes() || !h.actions.is_empty(),
            })
            .collect();
        let summary = format!("{} of {} messages from the last 30 days match; {} would change", rows.len(), r.scanned, r.changed());
        Preview { rows, summary }
    }
}

/// Press Preview: dry-run the draft against `cached` (the store's last
/// 30 days), with each message's Screener state from settings.
pub fn preview(settings: &Settings, pipeline: &Pipeline, draft: &RuleDraft, cached: &[MailItem], now_ms: i64) -> Result<Preview, RuleError> {
    let rule = draft.to_rule("preview")?;
    let report = pipeline.dry_run(&rule, cached, now_ms, |it| ClassifyContext {
        screener_on: settings.screener_on(&it.message.account_id.0),
        ..ClassifyContext::default()
    })?;
    Ok(Preview::from(&report))
}
