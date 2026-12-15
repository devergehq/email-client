//! The Received chain for the metadata panel (REQ-RDR-22).

use crate::headers::RawHeader;
use serde::{Deserialize, Serialize};

/// Hops slower than this are highlighted.
pub const SLOW_HOP_SECS: i64 = 60;

/// One row of the chain, origin first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hop {
    pub from_host: Option<String>,
    pub by_host: Option<String>,
    pub ip: Option<String>,
    pub tls: Option<String>,
    /// Unix seconds, if the date parsed.
    pub timestamp: Option<i64>,
    /// Seconds since the previous (older) hop; `None` for the origin or an unparsed date.
    pub delay_secs: Option<i64>,
    pub slow: bool,
    pub raw_value: String,
}

/// Build the chain from top-down headers, returned bottom-up (origin first).
pub fn received_chain(headers: &[RawHeader]) -> Vec<Hop> {
    let mut hops: Vec<Hop> = headers
        .iter()
        .filter(|h| h.is("Received"))
        .map(|h| parse_hop(&h.value, &h.raw_value))
        .collect();
    hops.reverse();
    let mut prev: Option<i64> = None;
    for hop in hops.iter_mut() {
        if let (Some(p), Some(t)) = (prev, hop.timestamp) {
            let d = t - p;
            hop.delay_secs = Some(d);
            hop.slow = d > SLOW_HOP_SECS;
        }
        if hop.timestamp.is_some() {
            prev = hop.timestamp;
        }
    }
    hops
}

/// Total transit: newest timestamp minus origin timestamp.
pub fn total_transit_secs(chain: &[Hop]) -> Option<i64> {
    let first = chain.iter().find_map(|h| h.timestamp)?;
    let last = chain.iter().rev().find_map(|h| h.timestamp)?;
    Some(last - first)
}

fn word_after(toks: &[&str], word: &str) -> Option<String> {
    toks.iter()
        .position(|t| t.eq_ignore_ascii_case(word))
        .and_then(|i| toks.get(i + 1))
        .map(|s| s.trim_end_matches([';', ',']).to_string())
}

fn parse_hop(value: &str, raw: &str) -> Hop {
    let (clauses, date) = match value.rfind(';') {
        Some(i) => (&value[..i], Some(value[i + 1..].trim())),
        None => (value, None),
    };
    // Tokens outside parentheses, for from/by.
    let mut outside = String::new();
    let mut depth = 0;
    for c in clauses.chars() {
        match c {
            '(' => {
                depth += 1;
                outside.push(' ');
            }
            ')' => {
                depth = (depth - 1).max(0);
                outside.push(' ');
            }
            _ if depth == 0 => outside.push(c),
            _ => {}
        }
    }
    let toks: Vec<&str> = outside.split_whitespace().collect();
    let from_host = word_after(&toks, "from");
    let by_host = word_after(&toks, "by");
    let ip = find_ip(clauses);
    let tls = find_tls(clauses);
    let timestamp = date
        .and_then(|d| mail_parser::DateTime::parse_rfc822(d))
        .map(|d| d.to_timestamp());
    Hop {
        from_host,
        by_host,
        ip,
        tls,
        timestamp,
        delay_secs: None,
        slow: false,
        raw_value: raw.to_string(),
    }
}

fn find_ip(s: &str) -> Option<String> {
    // Prefer a bracketed literal, then a parenthesised address.
    let mut candidates = Vec::new();
    for (open, close) in [('[', ']'), ('(', ')')] {
        let mut rest = s;
        while let Some(a) = rest.find(open) {
            let after = &rest[a + 1..];
            let Some(b) = after.find(close) else { break };
            candidates.push(after[..b].to_string());
            rest = &after[b + 1..];
        }
    }
    for c in candidates {
        for tok in c.split(|ch: char| ch.is_whitespace() || ch == '[' || ch == ']') {
            let t = tok.trim_start_matches("IPv6:");
            if t.parse::<std::net::IpAddr>().is_ok() {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn find_tls(s: &str) -> Option<String> {
    for tok in s.split(|c: char| c.is_whitespace() || c == ',' || c == '(' || c == ')') {
        if let Some(v) = tok.strip_prefix("version=") {
            if v.to_ascii_uppercase().starts_with("TLS") {
                return Some(v.to_string());
            }
        }
        let u = tok.to_ascii_uppercase();
        if u.starts_with("TLSV1") || u.starts_with("TLS1_") {
            return Some(tok.to_string());
        }
    }
    None
}
