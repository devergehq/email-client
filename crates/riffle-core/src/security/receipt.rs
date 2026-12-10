//! Read receipts (15 REQ-SEC-11; RFC 8098).
//!
//! Opening a message never sends anything. A `Disposition-Notification-To`
//! header can at most produce an inline prompt (off by default in
//! Settings), and sending the receipt is a human-only send through
//! `riffle_core::send`, which needs the `HumanCaller`.

use super::auth::Header;

/// The inline prompt the reader may show.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReceiptPrompt {
    pub notify_to: String,
    pub text: String,
}

/// What opening a message does about a receipt request. There is no
/// variant that sends.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ReceiptOnOpen {
    Nothing,
    Prompt(ReceiptPrompt),
}

/// Decide on open. `prompt_enabled` is the Settings switch (default off).
pub fn on_open(headers: &[Header], prompt_enabled: bool) -> ReceiptOnOpen {
    let Some(h) = headers.iter().find(|h| h.name.eq_ignore_ascii_case("Disposition-Notification-To")) else {
        return ReceiptOnOpen::Nothing;
    };
    if !prompt_enabled {
        return ReceiptOnOpen::Nothing;
    }
    ReceiptOnOpen::Prompt(ReceiptPrompt {
        notify_to: h.value.clone(),
        text: format!("The sender asked for a read receipt ({}). Send one?", h.value),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::auth::parse_headers;

    /// REQ-SEC-11: opening a message with `Disposition-Notification-To`
    /// never yields a send: nothing with the prompt off (the default), only
    /// an inline prompt with it on. `ReceiptOnOpen` has no sending variant.
    #[test]
    fn sec_11_read_receipt_never_sent_on_open() {
        let headers = parse_headers("From: a@example.com\nDisposition-Notification-To: a@example.com\nSubject: hi\n\n");
        assert_eq!(on_open(&headers, false), ReceiptOnOpen::Nothing);
        match on_open(&headers, true) {
            ReceiptOnOpen::Prompt(p) => {
                assert_eq!(p.notify_to, "a@example.com");
                assert!(p.text.contains("Send one?"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(on_open(&parse_headers("From: a@example.com\n\n"), true), ReceiptOnOpen::Nothing);
    }
}
