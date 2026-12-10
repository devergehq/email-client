//! The composer and the HTML preview render quoted content under the
//! reader's remote-content policy (05 D7, REQ-CMP-45): the same sanitiser,
//! the same allow decision for the quoted sender, and the same tracker rule.
//! Only resources decided `Fetch` are ever requested.

use super::quote::Quote;
use riffle_render::fetch::Fetcher;
use riffle_render::remote::{decide, Decision, RemotePolicy, TrackerList};
use riffle_render::sanitize::sanitize;

/// The remote resources of some compose HTML that may load, with their URLs.
pub fn decisions(html: &str, quote: &Quote, policy: &RemotePolicy) -> Vec<(String, Decision)> {
    let s = sanitize(html);
    let d = decide(&s.resources, policy.allows(&quote.sender), &TrackerList::bundled());
    s.resources.into_iter().map(|r| r.url).zip(d).collect()
}

/// Fetch what the policy allows through `fetcher`; returns how many were fetched.
pub fn fetch_allowed(html: &str, quote: &Quote, policy: &RemotePolicy, fetcher: &dyn Fetcher) -> usize {
    let mut n = 0;
    for (url, d) in decisions(html, quote, policy) {
        if d == Decision::Fetch && fetcher.get(&url).is_ok() {
            n += 1;
        }
    }
    n
}
