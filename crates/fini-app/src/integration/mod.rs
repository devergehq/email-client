//! The integration seam: fini-sync, fini-rules and fini-triage composed
//! into the running app (owner: build-inbox-integration).
//!
//! - [`item`]: `fini_rules::MailItem` at ingest, with local DKIM/DMARC.
//! - [`engine`]: [`Integration`] (sync side) and [`Hub`] (shared with the UI),
//!   and [`OutboxSink`], triage's `LabelSink` over sync's outbox.
//! - [`mirror`]: the triage model into the shell's `Mailbox`.
//! - [`runtime`]: the one async executor, [`spawn`], and [`boot`].
//! - [`search`]: live search over the hub's providers ([`search::HubBackend`]).

pub mod engine;
pub mod item;
pub mod mirror;
pub mod offline;
pub mod runtime;
pub mod search;

pub use engine::{Cmd, Hub, Integration, Notifier, OutboxSink, PlatformNotifier, RecordingNotifier};
pub use runtime::{boot, claim_human, hub, install, spawn, Boot};
