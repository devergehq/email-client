//! riffle-rules: the deterministic rules engine (08 "Rules engine", 03
//! "How classification works").
//!
//! - [`pipeline`]: stages 1–8 (REQ-TRI-07, REQ-AGT-23), no network or model.
//! - [`pack`]: shipped critical detector and notification packs, loaded as
//!   data (REQ-TRI-10, REQ-AGT-24).
//! - [`rule`]: user rules, their conditions and non-class actions.
//! - [`memory`]: sender memory (stage 3).
//! - [`keywords`]: the possibly-critical scan (REQ-TRI-38).
//! - [`dryrun`]: rule preview against cached mail (REQ-AGT-25).
//! - [`item`]: the classifier's input envelope.

pub mod classname;
pub mod dryrun;
pub mod item;
pub mod keywords;
pub mod memory;
pub mod pack;
pub mod pipeline;
pub mod rule;

pub use dryrun::{DryRunHit, DryRunReport};
pub use item::{AuthResults, AuthVerdict, DkimSignature, MailItem};
pub use keywords::{KeywordHit, KeywordList};
pub use memory::{MemoryEntry, SenderKey, SenderMemory};
pub use pack::{DetectorHit, PackSet};
pub use pipeline::{agent_class, header_heuristic, Classification, ClassifyContext, Pipeline, Stage, LOOKALIKE_WARNING};
pub use rule::{Condition, RuleAction, RuleError, RuleFile, UserRule};
