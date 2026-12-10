//! 03's classification pipeline (REQ-TRI-07, REQ-AGT-23): stages 1–8 run on
//! every new message before it is shown, with no network or model.
//!
//! | Stage | Source |
//! |---|---|
//! | 1 | Thread-level user override (Reclassify…) |
//! | 2 | User rules |
//! | 3 | Sender memory |
//! | 4 | Critical detectors (authenticated matches outrank 2 and 3, D17) |
//! | 5 | Notification packs |
//! | 6 | Agent input label `ai/class/*` (raise-only over 2–5, D82) |
//! | 7 | Header heuristics |
//! | 8 | Default |

use crate::item::MailItem;
use crate::memory::SenderMemory;
use crate::pack::PackSet;
use crate::rule::{CompiledRule, RuleAction, RuleError, UserRule};
use riffle_core::{Label, LabelDelta, MailClass, Message};

/// The stage that decided a message's class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stage {
    UserOverride = 1,
    UserRule = 2,
    SenderMemory = 3,
    CriticalDetector = 4,
    NotificationPack = 5,
    Agent = 6,
    HeaderHeuristic = 7,
    Default = 8,
}

impl Stage {
    pub fn number(self) -> u8 {
        self as u8
    }

    /// Stages 1–5: user override, rules, memory, detectors, packs. Mail
    /// decided here bypasses the Screener (REQ-TRI-35), and stage 6 may
    /// not lower it (REQ-TRI-12).
    pub fn is_recognised(self) -> bool {
        self.number() <= 5
    }

    /// "Unclassified" means decided at stage 7 or 8 (REQ-TRI-33).
    pub fn is_unclassified(self) -> bool {
        matches!(self, Stage::HeaderHeuristic | Stage::Default)
    }
}

/// Per-message context the pipeline needs from outside the message.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClassifyContext {
    /// The thread's stage-1 override (Reclassify…), if any.
    pub thread_override: Option<MailClass>,
    /// The sender is on the account's screened-in list.
    pub screened_in: bool,
    /// The Screener is on for the account.
    pub screener_on: bool,
}

/// The pipeline's verdict on one message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classification {
    pub class: MailClass,
    pub stage: Stage,
    /// The reason shown in the metadata panel (REQ-TRI-33, REQ-TRI-41).
    pub reason: String,
    /// The detector that matched, when stage 4 was involved.
    pub detector: Option<String>,
    /// Rule or memory entry an authenticated detector overrode.
    pub overridden: Option<String>,
    /// "Looks like a security alert but failed authentication"
    /// (REQ-TRI-11, REQ-AGT-24).
    pub auth_warning: bool,
    /// Non-class actions of every matching user rule, up to a `stop`.
    pub actions: Vec<RuleAction>,
    /// Ids of the user rules that matched (class or action).
    pub matched_rules: Vec<String>,
}

impl Classification {
    pub fn is_unclassified(&self) -> bool {
        self.stage.is_unclassified()
    }

    /// The label change that leaves exactly one `riffle/class/*` label on
    /// the message: this class (REQ-TRI-14, REQ-AGT-23).
    pub fn class_delta(&self, m: &Message) -> LabelDelta {
        let others: Vec<Label> = MailClass::ALL.into_iter().filter(|c| *c != self.class).map(Label::Class).collect();
        LabelDelta::effective(m, &[Label::Class(self.class)], &others)
    }
}

pub const LOOKALIKE_WARNING: &str = "Looks like a security alert but failed authentication";

/// The class an agent asked for through the stage-6 input label
/// `ai/class/<class>` (08 D82), if any.
pub fn agent_class(m: &Message) -> Option<MailClass> {
    m.labels.iter().find_map(|l| match l {
        Label::Ai(p) => p.strip_prefix("class/").and_then(crate::classname::parse),
        _ => None,
    })
}

/// The rules engine: compiled user rules, sender memory and packs.
#[derive(Clone, Debug, Default)]
pub struct Pipeline {
    rules: Vec<CompiledRule>,
    pub memory: SenderMemory,
    pub packs: PackSet,
}

impl Pipeline {
    pub fn new(rules: &[UserRule], memory: SenderMemory, packs: PackSet) -> Result<Self, RuleError> {
        Ok(Pipeline { rules: rules.iter().map(UserRule::compile).collect::<Result<_, _>>()?, memory, packs })
    }

    /// Shipped packs only: no user rules, no memory (REQ-AGT-24).
    pub fn shipped() -> Self {
        Pipeline { rules: vec![], memory: SenderMemory::default(), packs: PackSet::shipped() }
    }

    pub fn rules(&self) -> impl Iterator<Item = &UserRule> {
        self.rules.iter().map(|r| &r.rule)
    }

    pub fn set_rules(&mut self, rules: &[UserRule]) -> Result<(), RuleError> {
        self.rules = rules.iter().map(UserRule::compile).collect::<Result<_, _>>()?;
        Ok(())
    }

    /// Append one rule (new rules go last).
    pub fn push_rule(&mut self, rule: &UserRule) -> Result<(), RuleError> {
        self.rules.push(rule.compile()?);
        Ok(())
    }

    /// True when some enabled user rule matches the message (a first-time
    /// sender is one "not matched by a user rule", 03 Screener).
    pub fn any_rule_matches(&self, it: &MailItem) -> bool {
        self.rules.iter().any(|r| r.matches(it))
    }

    pub fn classify(&self, it: &MailItem, ctx: &ClassifyContext) -> Classification {
        // Stage 2's pass also collects non-class actions (08).
        let mut actions = vec![];
        let mut matched_rules = vec![];
        let mut rule_hit: Option<&UserRule> = None;
        for r in &self.rules {
            if !r.matches(it) {
                continue;
            }
            matched_rules.push(r.rule.id.clone());
            if rule_hit.is_none() && r.rule.class.is_some() {
                rule_hit = Some(&r.rule);
            }
            let stop = r.rule.actions.contains(&RuleAction::Stop);
            actions.extend(r.rule.actions.iter().filter(|a| **a != RuleAction::Stop).cloned());
            if stop {
                break;
            }
        }
        let mk = |class, stage, reason: String| Classification {
            class,
            stage,
            reason,
            detector: None,
            overridden: None,
            auth_warning: false,
            actions: actions.clone(),
            matched_rules: matched_rules.clone(),
        };

        // Stage 1: a decision about this specific thread wins over all.
        if let Some(c) = ctx.thread_override {
            return mk(c, Stage::UserOverride, format!("Reclassified by you as {}", c.short_name()));
        }

        let memory_hit = self.memory.lookup(it);
        let detector = self.packs.detect(it);

        // Stages 2–5, with D17: an authenticated detector outranks a rule
        // (unless it opts in) and memory.
        let mut base: Option<Classification> = None;
        if let Some(hit) = detector.as_ref().filter(|h| h.authenticated) {
            let opted_in = rule_hit.filter(|r| r.applies_to_critical);
            if let Some(r) = opted_in {
                base = Some(mk(r.class.unwrap(), Stage::UserRule, format!("Rule '{}'", r.display_name())));
            } else {
                let overridden = rule_hit
                    .map(|r| format!("rule '{}'", r.display_name()))
                    .or_else(|| memory_hit.as_ref().map(|(k, c)| format!("sender memory '{} → {}'", k.describe(), c.short_name())));
                let mut c = mk(
                    MailClass::Critical,
                    Stage::CriticalDetector,
                    match &overridden {
                        Some(o) => format!("Critical detector: {} (overrode {o})", hit.name),
                        None => format!("Critical detector: {}", hit.name),
                    },
                );
                c.detector = Some(hit.name.clone());
                c.overridden = overridden;
                base = Some(c);
            }
        }
        if base.is_none() {
            if let Some(r) = rule_hit {
                base = Some(mk(r.class.unwrap(), Stage::UserRule, format!("Rule '{}'", r.display_name())));
            } else if let Some((k, c)) = &memory_hit {
                base = Some(mk(*c, Stage::SenderMemory, format!("Always {} for {}", c.short_name(), k.describe())));
            } else if let Some(hit) = &detector {
                // Unauthenticated detector match: Important, flagged.
                let mut c = mk(MailClass::Important, Stage::CriticalDetector, format!("{LOOKALIKE_WARNING} ({})", hit.name));
                c.detector = Some(hit.name.clone());
                c.auth_warning = true;
                base = Some(c);
            } else if let Some(n) = self.packs.notification(it) {
                base = Some(mk(n.class, Stage::NotificationPack, format!("{} pack: {}", n.service, n.name)));
            }
        }

        // Stage 6: the agent may raise a 2–5 class, or decide when 2–5 did not.
        let agent = agent_class(&it.message);
        if let Some(b) = base {
            return match agent {
                Some(a) if a > b.class => {
                    let mut c = b.clone();
                    c.class = a;
                    c.stage = Stage::Agent;
                    c.reason = format!("Raised by agent to {} (was {})", a.short_name(), b.reason);
                    c
                }
                _ => b,
            };
        }
        if let Some(a) = agent {
            return mk(a, Stage::Agent, format!("Agent: {}", a.short_name()));
        }

        // Stage 7: header heuristics.
        if let Some(c) = header_heuristic(it) {
            return mk(c, Stage::HeaderHeuristic, "Unclassified (header heuristic)".into());
        }

        // Stage 8: default. Gmail's IMPORTANT counts only here (D12).
        let person_mail = !it.has_list_or_bulk_headers() && (ctx.screened_in || !ctx.screener_on);
        let class = if it.message.labels.contains(&Label::Important) || person_mail { MailClass::Important } else { MailClass::Notification };
        mk(class, Stage::Default, "Unclassified (default)".into())
    }
}

/// Stage 7 (REQ-TRI-09): standard headers and Gmail categories.
pub fn header_heuristic(it: &MailItem) -> Option<MailClass> {
    let prec = it.precedence();
    if (it.has_header("List-Unsubscribe") && prec.as_deref() == Some("bulk")) || it.has_category("PROMOTIONS") {
        return Some(MailClass::Marketing);
    }
    if it.auto_submitted()
        || it.has_header("List-Id")
        || matches!(prec.as_deref(), Some("list" | "bulk" | "junk"))
        || it.has_category("UPDATES")
        || it.has_category("SOCIAL")
        || it.has_category("FORUMS")
        || it.from_noreply()
    {
        return Some(MailClass::Notification);
    }
    None
}
