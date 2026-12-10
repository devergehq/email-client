//! Pure security policy (15). No IO: the reader, renderer and app call
//! these and act on what they return.
//!
//! - [`auth`]: the one trusted provider verdict (D4, REQ-SEC-13).
//! - [`phishing`]: auth banner and reply gate, sender warnings, punycode and
//!   link checks (REQ-SEC-15, 16, 17).
//! - [`remote`]: remote-content gate and tracker rule (REQ-SEC-08, 10, 12).
//! - [`receipt`]: read receipts are never sent on open (REQ-SEC-11).
//! - [`redact`]: log and error scrubbing (REQ-SEC-04).

pub mod auth;
pub mod phishing;
pub mod receipt;
pub mod redact;
pub mod remote;
