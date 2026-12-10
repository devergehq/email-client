//! `riffle/status`: a one-line JSON-RPC request on the local socket that answers with each
//! account's state (14 REQ-PLT-18 states) and last sync, for `riffle doctor` (REQ-PLT-23).
//! It reads state only; it needs no client token because it exposes no mail.

use std::io::{BufRead, BufReader};

use serde::{Deserialize, Serialize};

pub const METHOD: &str = "riffle/status";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountStatus {
    /// Riffle's account id (not the address: the doctor output may be pasted in an issue).
    pub id: String,
    pub provider: String,
    /// `syncing`, `up to date`, `offline`, `auth expired` or `error <reason>`.
    pub state: String,
    /// RFC 3339, or `None` before the first sync.
    pub last_sync: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusReport {
    pub version: String,
    pub accounts: Vec<AccountStatus>,
}

pub fn request_line() -> String {
    format!("{}\n", serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": METHOD }))
}

/// Server side: whether `line` is a status request.
pub fn is_status_request(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line)
        .map(|v| v["method"] == METHOD)
        .unwrap_or(false)
}

pub fn response_line(report: &StatusReport) -> String {
    format!("{}\n", serde_json::json!({ "jsonrpc": "2.0", "id": 1, "result": report }))
}

/// Client side: sends the request on `stream` and reads the one-line answer.
pub fn query(stream: &mut dyn riffle_platform::IpcStream) -> std::io::Result<StatusReport> {
    stream.write_all(request_line().as_bytes())?;
    stream.flush()?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    let v: serde_json::Value = serde_json::from_str(&line).map_err(std::io::Error::other)?;
    serde_json::from_value(v["result"].clone()).map_err(std::io::Error::other)
}
