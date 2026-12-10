//! `riffle-send`: the only send code in Riffle (14 crate layout, D32, REQ-PLT-24).
//!
//! - [`gmail::GmailSendProvider`] implements `riffle_core::SendProvider` over the Gmail REST
//!   API (`messages.send`, `drafts.send`).
//! - [`outbox::Outbox`] holds sends attempted offline (REQ-PLT-17).
//!
//! Every public entry point takes a `&HumanCaller`. Only `riffle-app` and `riffle-sendd`
//! depend on this crate; `riffle-mcp` and `riffle-agent` cannot reach it (REQ-PLT-24).

pub mod gmail;
pub mod outbox;
#[cfg(feature = "test-support")]
pub mod mock;

pub use gmail::{AccessTokenSource, GmailSendProvider};
pub use outbox::{FlushReport, Outbox, OutboxItem, OutboxState};
