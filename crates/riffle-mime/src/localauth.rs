//! Local DKIM and DMARC-alignment re-verification with mail-auth (REQ-SEC-14, REQ-RDR-20).
//!
//! Runs at **sync time**: [`verify_at_sync`] asks a [`TxtSource`] for the DKIM
//! key and DMARC records, then runs mail-auth against those answers only.
//! mail-auth gets a resolver with no name servers, so a record we did not
//! supply cannot turn into a network query. The result is stored with the
//! message ([`LocalAuthResult`] is serialisable), and the display path
//! ([`crate::metadata`]) takes the stored value, so opening a message has no
//! way to make a lookup. SPF is never checked locally (D4, D61).

use crate::authres::AuthStatus;
use crate::headers::{address_domain, first, parse_header_section};
use mail_auth::dkim::DomainKey;
use mail_auth::dmarc::DmarcRecord as Dmarc;
use mail_auth::dns::{DnsCache, NoCache, Parameters, ResolverCache, TxtRecord, TxtRecordParser};
use mail_auth::hickory_resolver::config::{ResolverConfig, ResolverOpts};
use mail_auth::{AuthenticatedMessage, DkimResult, DmarcResult, MessageAuthenticator, SpfOutput};
use serde::{Deserialize, Serialize};
use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Answers DNS TXT questions at sync time. Production wraps the system resolver;
/// tests use a map and count queries.
pub trait TxtSource {
    /// TXT strings at `name` (no trailing dot), each with its character strings joined.
    fn txt(&self, name: &str) -> Option<Vec<String>>;
}

/// One locally verified DKIM signature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalDkim {
    pub domain: String,
    pub selector: String,
    pub status: AuthStatus,
}

/// The stored result of local re-verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LocalAuthResult {
    pub dkim: Vec<LocalDkim>,
    /// DMARC with DKIM alignment only (SPF is not evaluated locally).
    pub dmarc: Option<AuthStatus>,
    pub dmarc_domain: Option<String>,
}

#[derive(Default)]
struct MapCache(Mutex<HashMap<Box<str>, TxtRecord>>);

impl ResolverCache<Box<str>, TxtRecord> for MapCache {
    fn get<Q>(&self, name: &Q) -> Option<TxtRecord>
    where
        Box<str>: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.0.lock().unwrap().get(name).cloned()
    }
    fn remove<Q>(&self, name: &Q) -> Option<TxtRecord>
    where
        Box<str>: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.0.lock().unwrap().remove(name)
    }
    fn insert(&self, key: Box<str>, value: TxtRecord, _valid_until: Instant) {
        self.0.lock().unwrap().insert(key, value);
    }
}

struct Caches {
    txt: MapCache,
}

impl DnsCache for Caches {
    type Txt = MapCache;
    type Mx = NoCache;
    type Ipv4 = NoCache;
    type Ipv6 = NoCache;
    type Ptr = NoCache;
    fn txt(&self) -> Option<&MapCache> {
        Some(&self.txt)
    }
    fn mx(&self) -> Option<&NoCache> {
        None
    }
    fn ipv4(&self) -> Option<&NoCache> {
        None
    }
    fn ipv6(&self) -> Option<&NoCache> {
        None
    }
    fn ptr(&self) -> Option<&NoCache> {
        None
    }
}

fn fqdn(name: &str) -> Box<str> {
    let mut s = name.trim_end_matches('.').to_ascii_lowercase();
    s.push('.');
    s.into_boxed_str()
}

fn add<T>(caches: &Caches, src: &dyn TxtSource, name: &str)
where
    T: TxtRecordParser + Into<TxtRecord> + mail_auth::dns::UnwrapTxtRecord,
{
    let key = fqdn(name);
    let until = Instant::now() + Duration::from_secs(3600);
    let rec: TxtRecord = match src.txt(name.trim_end_matches('.')) {
        Some(records) => {
            let bytes: Vec<Vec<u8>> = records.into_iter().map(|r| r.into_bytes()).collect();
            T::parse_records(&bytes).into()
        }
        None => TxtRecord::Error(mail_auth::Error::Dns(mail_auth::DnsError::RecordNotFound(
            mail_auth::hickory_resolver::proto::op::ResponseCode::NXDomain),
        )),
    };
    caches.txt.insert(key, rec, until);
}

fn map_dkim(r: &DkimResult) -> AuthStatus {
    match r {
        DkimResult::Pass => AuthStatus::Pass,
        // A body altered after signing is a verification failure (RFC 6376 §6.3 PERMFAIL),
        // shown as "fail" beside the provider's result (REQ-RDR-20).
        DkimResult::Neutral(mail_auth::Error::Dkim(mail_auth::dkim::DkimError::BodyHashMismatch)) => {
            AuthStatus::Fail
        }
        DkimResult::Neutral(_) => AuthStatus::Neutral,
        DkimResult::Fail(_) => AuthStatus::Fail,
        DkimResult::PermError(_) => AuthStatus::PermError,
        DkimResult::TempError(_) => AuthStatus::TempError,
        DkimResult::None => AuthStatus::None,
    }
}

fn map_dmarc(r: &DmarcResult) -> AuthStatus {
    match r {
        DmarcResult::Pass => AuthStatus::Pass,
        DmarcResult::Fail(_) => AuthStatus::Fail,
        DmarcResult::TempError(_) => AuthStatus::TempError,
        DmarcResult::PermError(_) => AuthStatus::PermError,
        DmarcResult::None => AuthStatus::None,
    }
}

/// Verify DKIM signatures and DMARC (DKIM alignment) of `raw`, using only `src` for DNS.
pub fn verify_at_sync(raw: &[u8], src: &dyn TxtSource) -> LocalAuthResult {
    let Some(msg) = AuthenticatedMessage::parse(raw) else {
        return LocalAuthResult::default();
    };
    let caches = Caches { txt: MapCache::default() };

    // DKIM keys for every signature.
    for h in msg.dkim_signatures() {
        let s = &h.header;
        let name = format!("{}._domainkey.{}", s.s, s.d);
        add::<DomainKey>(&caches, src, &name);
    }
    // DMARC record for the From domain and each parent (organisational domain fallback).
    let headers = parse_header_section(raw);
    let from_domain = first(&headers, "From").and_then(|h| address_domain(&h.value));
    if let Some(d) = &from_domain {
        let labels: Vec<&str> = d.split('.').collect();
        for i in 0..labels.len() {
            add::<Dmarc>(&caches, src, &format!("_dmarc.{}", labels[i..].join(".")));
        }
    }

    // A resolver with no name servers: any lookup not answered from the cache fails.
    let auth = MessageAuthenticator::new(ResolverConfig::from_parts(None, vec![], vec![]), ResolverOpts::default())
        .expect("empty resolver builds");

    let dkim_out = pollster::block_on(auth.verify_dkim(Parameters::new(&msg).with_cache(&caches)));
    let dkim: Vec<LocalDkim> = dkim_out
        .iter()
        .map(|o| {
            let (domain, selector) = o
                .signature()
                .map(|s| (s.d.to_ascii_lowercase(), s.s.to_string()))
                .unwrap_or_default();
            LocalDkim {
                domain,
                selector,
                status: map_dkim(o.result()),
            }
        })
        .collect();

    let mut dmarc = None;
    if let Some(d) = &from_domain {
        let spf = SpfOutput::new(d.clone());
        let params = mail_auth::dmarc::verify::DmarcParameters::new(&msg, &dkim_out, d, &spf);
        let out = pollster::block_on(auth.verify_dmarc(Parameters::new(params).with_cache(&caches)));
        // DKIM alignment only: SPF is not evaluated locally.
        dmarc = Some(match out.dkim_result() {
            DmarcResult::None if !out.domain().is_empty() => AuthStatus::Fail,
            r => map_dmarc(r),
        });
        if out.domain().is_empty() {
            dmarc = Some(AuthStatus::None);
        }
    }
    LocalAuthResult {
        dkim,
        dmarc,
        dmarc_domain: from_domain,
    }
}

/// The production [`TxtSource`]: DNS TXT queries through the **system resolver**
/// (`/etc/resolv.conf`, or the macOS SystemConfiguration store, via hickory), the only
/// sender-naming DNS traffic REQ-USR-10 (c) and REQ-SEC-27 (c) allow. It is called only from
/// [`verify_at_sync`], which runs when a message is synced, never when it is opened.
///
/// Each lookup runs on its own short-lived thread with a current-thread tokio runtime, so
/// it is safe to call from synchronous code, from `spawn_blocking`, or from a thread that is
/// already inside another runtime (a nested `block_on` would panic).
pub struct SystemTxtSource {
    timeout: Duration,
    queries: std::sync::atomic::AtomicU64,
}

impl Default for SystemTxtSource {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemTxtSource {
    pub fn new() -> Self {
        Self::with_timeout(Duration::from_secs(5))
    }

    /// As [`SystemTxtSource::new`], giving up on a lookup after `timeout` (it then reads as
    /// "no record", so the signature verifies as `TempError`/`None`, never `Pass`).
    pub fn with_timeout(timeout: Duration) -> Self {
        SystemTxtSource { timeout, queries: std::sync::atomic::AtomicU64::new(0) }
    }

    /// TXT queries made so far (diagnostics and tests).
    pub fn queries(&self) -> u64 {
        self.queries.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl TxtSource for SystemTxtSource {
    fn txt(&self, name: &str) -> Option<Vec<String>> {
        use mail_auth::hickory_resolver::proto::rr::RData;
        use mail_auth::hickory_resolver::TokioResolver;
        self.queries.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let fq = format!("{}.", name.trim_end_matches('.'));
        let timeout = self.timeout;
        std::thread::scope(|s| {
            s.spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
                rt.block_on(async move {
                    let resolver = TokioResolver::builder_tokio().ok()?.build().ok()?;
                    let lookup = tokio::time::timeout(timeout, resolver.txt_lookup(fq)).await.ok()?.ok()?;
                    let out: Vec<String> = lookup
                        .answers()
                        .iter()
                        .filter_map(|r| match &r.data {
                            RData::TXT(t) => Some(t.txt_data.iter().map(|p| String::from_utf8_lossy(p)).collect::<String>()),
                            _ => None,
                        })
                        .collect();
                    if out.is_empty() { None } else { Some(out) }
                })
            })
            .join()
            .ok()
            .flatten()
        })
    }
}
