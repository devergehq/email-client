//! Rule dry-run (REQ-AGT-25): before a rule is saved, show which cached
//! messages from the last 30 days it would match and what would change.
//! Pure: it reads the cache and writes nothing.

use crate::item::MailItem;
use crate::pipeline::{ClassifyContext, Pipeline, Stage};
use crate::rule::{RuleAction, RuleError, UserRule};
use fini_core::{class::class_of, MailClass, MessageId};

pub const DRY_RUN_WINDOW_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// One cached message the rule would match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DryRunHit {
    pub message: MessageId,
    pub subject: String,
    pub from: String,
    pub date_ms: i64,
    /// The class the message carries now (its `Fini/<class>` label).
    pub current_class: Option<MailClass>,
    /// The class it would get with the rule saved.
    pub new_class: MailClass,
    pub new_stage: Stage,
    /// The rule's non-class actions that would apply.
    pub actions: Vec<RuleAction>,
}

impl DryRunHit {
    pub fn class_changes(&self) -> bool {
        self.current_class != Some(self.new_class)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DryRunReport {
    /// Matches, newest first.
    pub hits: Vec<DryRunHit>,
    /// Cached messages inside the window that were checked.
    pub scanned: usize,
}

impl DryRunReport {
    pub fn changed(&self) -> usize {
        self.hits.iter().filter(|h| h.class_changes() || !h.actions.is_empty()).count()
    }
}

impl Pipeline {
    /// Dry-run `rule` (appended after the saved rules, where Save puts it)
    /// against cached mail from the 30 days before `now_ms`. `context`
    /// supplies each message's classify context (thread override, Screener).
    pub fn dry_run(
        &self,
        rule: &UserRule,
        cached: &[MailItem],
        now_ms: i64,
        context: impl Fn(&MailItem) -> ClassifyContext,
    ) -> Result<DryRunReport, RuleError> {
        let compiled = rule.compile()?;
        let mut with_rule = self.clone();
        with_rule.push_rule(rule)?;
        let mut report = DryRunReport::default();
        for it in cached.iter().filter(|it| it.message.date_ms >= now_ms - DRY_RUN_WINDOW_MS && it.message.date_ms <= now_ms) {
            report.scanned += 1;
            if !compiled.matches(it) {
                continue;
            }
            let c = with_rule.classify(it, &context(it));
            let actions = if c.matched_rules.contains(&rule.id) {
                rule.actions.iter().filter(|a| **a != RuleAction::Stop).cloned().collect()
            } else {
                vec![] // an earlier rule's stop shadows this one
            };
            report.hits.push(DryRunHit {
                message: it.message.id.clone(),
                subject: it.message.subject.clone(),
                from: it.from_email(),
                date_ms: it.message.date_ms,
                current_class: class_of(&it.message.labels),
                new_class: c.class,
                new_stage: c.stage,
                actions,
            });
        }
        report.hits.sort_by_key(|h| std::cmp::Reverse(h.date_ms));
        Ok(report)
    }
}
