//! The MVP search path (07 "How they combine", online, no local index): the
//! query fans out to every routed account in parallel; pages stream into the
//! merge as each account answers (REQ-SRC-02, REQ-SRC-06); a failing account
//! shows a chip while the others display (REQ-SRC-05); late pages are
//! backfilled (REQ-SRC-28); and recently synced messages are matched locally
//! (REQ-SRC-23).

use super::local::{matches, Doc};
use super::merge::Merge;
use super::plan::{plan, AccountPlan, Plan, SearchAccount};
use super::query::{parse, Node, ParseError};
use super::source::{Hit, Page, SearchError, SearchSource, PAGE_SIZE};
use futures::stream::{FuturesUnordered, StreamExt};
use riffle_core::class::MailClass;
use riffle_core::ids::AccountId;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

/// `agent:` and Local-only `class:` intersect at most this many pages per account.
pub const INTERSECT_PAGES: usize = 10;
/// An account slower than this is shown as pending (07 "Slow accounts").
pub const PENDING_AFTER: Duration = Duration::from_secs(1);
/// Recently synced messages are matched locally for this long (REQ-SRC-23).
pub const RECENT_WINDOW_MS: i64 = 5 * 60 * 1000;
/// Load more repeats until this many new rows are shown.
pub const LOAD_MORE_ROWS: usize = 25;

/// What the store and audit log answer locally.
pub trait LocalData: Send + Sync {
    /// Messages of `class` on a Local-only account, newest first (D16).
    fn class_messages(&self, account: &AccountId, class: MailClass) -> Vec<Hit>;
    /// Message ids an agent client touched, from the audit log.
    fn audit_ids(&self, account: &AccountId, client: &str) -> Vec<String>;
    /// Messages synced at or after `since_ms`, with their searchable text.
    fn synced_since(&self, since_ms: i64) -> Vec<(Hit, Doc)>;
}

/// No local data (tests of the pure provider path).
pub struct NoLocal;
impl LocalData for NoLocal {
    fn class_messages(&self, _: &AccountId, _: MailClass) -> Vec<Hit> {
        vec![]
    }
    fn audit_ids(&self, _: &AccountId, _: &str) -> Vec<String> {
        vec![]
    }
    fn synced_since(&self, _: i64) -> Vec<(Hit, Doc)> {
        vec![]
    }
}

pub struct Engine {
    pub accounts: Vec<(SearchAccount, Arc<dyn SearchSource>)>,
    pub local: Arc<dyn LocalData>,
}

/// One running search.
pub struct Session {
    pub query: Node,
    pub plan: Plan,
    pub merge: Merge,
    plans: Vec<AccountPlan>,
    sources: Vec<(AccountId, Arc<dyn SearchSource>)>,
    local: Arc<dyn LocalData>,
}

impl Engine {
    /// Parse and plan `text`. A query that does not parse is never sent
    /// (REQ-SRC-07).
    pub fn start(&self, text: &str, now_ms: i64) -> Result<Option<Session>, ParseError> {
        let Some(query) = parse(text)? else { return Ok(None) };
        let accounts: Vec<SearchAccount> = self.accounts.iter().map(|(a, _)| a.clone()).collect();
        let plan = plan(&query, &accounts);
        let mut merge = Merge::new(plan.accounts.iter().map(|p| p.account.clone()));
        let routed: BTreeSet<AccountId> = plan.accounts.iter().map(|p| p.account.clone()).collect();
        // REQ-SRC-23: messages synced in the last five minutes, matched here.
        if plan.accounts.iter().all(|p| p.agents.is_empty() && p.local_class.is_none()) {
            merge.local = self
                .local
                .synced_since(now_ms - RECENT_WINDOW_MS)
                .into_iter()
                .filter(|(h, d)| routed.contains(&h.account) && matches(&query, d))
                .map(|(h, _)| h)
                .collect();
        }
        Ok(Some(Session {
            query,
            plans: plan.accounts.clone(),
            plan,
            merge,
            sources: self.accounts.iter().map(|(a, s)| (a.id.clone(), s.clone())).collect(),
            local: self.local.clone(),
        }))
    }
}

/// Fetch one account's first page under its plan.
async fn first_page(p: AccountPlan, src: Arc<dyn SearchSource>, local: Arc<dyn LocalData>) -> (AccountId, Result<Page, SearchError>) {
    let a = p.account.clone();
    let r = async {
        if !p.agents.is_empty() {
            let ids: BTreeSet<String> = p.agents.iter().flat_map(|c| local.audit_ids(&p.account, c)).collect();
            return match &p.q {
                None => {
                    let mut hits = src.messages(&ids.into_iter().collect::<Vec<_>>()).await?;
                    hits.sort_by(|x, y| y.date_ms.cmp(&x.date_ms));
                    Ok(Page { hits, next: None })
                }
                Some(q) => intersect(&*src, q, |h| ids.contains(h.message.as_str())).await,
            };
        }
        if let Some(c) = p.local_class {
            let set = local.class_messages(&p.account, c);
            return match &p.q {
                None => Ok(Page { hits: set, next: None }),
                Some(q) => {
                    let ids: BTreeSet<_> = set.iter().map(|h| h.thread.clone()).collect();
                    intersect(&*src, q, |h| ids.contains(&h.thread)).await
                }
            };
        }
        match &p.q {
            Some(q) => src.threads(q, None, PAGE_SIZE).await,
            None => Ok(Page::default()),
        }
    }
    .await;
    (a, r)
}

/// A provider query intersected with a local set, over at most 10 pages.
async fn intersect(src: &dyn SearchSource, q: &str, keep: impl Fn(&Hit) -> bool) -> Result<Page, SearchError> {
    let mut out = vec![];
    let mut token: Option<String> = None;
    for _ in 0..INTERSECT_PAGES {
        let p = src.threads(q, token.as_deref(), PAGE_SIZE).await?;
        out.extend(p.hits.into_iter().filter(|h| keep(h)));
        token = p.next;
        if token.is_none() {
            break;
        }
    }
    Ok(Page { hits: out, next: None })
}

impl Session {
    fn source(&self, a: &AccountId) -> Option<Arc<dyn SearchSource>> {
        self.sources.iter().find(|(x, _)| x == a).map(|(_, s)| s.clone())
    }

    fn plan_for(&self, a: &AccountId) -> Option<&AccountPlan> {
        self.plans.iter().find(|p| &p.account == a)
    }

    /// Run the first page on every routed account, calling `update` each
    /// time the merge changes: as each account answers, and once when slow
    /// accounts become pending.
    pub async fn run(&mut self, mut update: impl FnMut(&Merge)) {
        let mut futs = FuturesUnordered::new();
        for p in self.plans.clone() {
            if let Some(src) = self.source(&p.account) {
                self.merge.state(&p.account).pages += 1;
                futs.push(first_page(p, src, self.local.clone()));
            }
        }
        let pending = tokio::time::sleep(PENDING_AFTER);
        tokio::pin!(pending);
        let mut pending_fired = false;
        loop {
            tokio::select! {
                next = futs.next() => {
                    let Some((a, r)) = next else { break };
                    let bottom = self.merge.shown().last().map(|h| h.date_ms);
                    let late = self.merge.state(&a).pending;
                    match r {
                        Ok(p) => self.merge.page(&a, p),
                        Err(e) => self.merge.fail(&a, e),
                    }
                    if late {
                        self.backfill(&a, bottom).await;
                    }
                    update(&self.merge);
                }
                _ = &mut pending, if !pending_fired => {
                    pending_fired = true;
                    for st in self.merge.accounts.values_mut() {
                        if !st.answered && st.error.is_none() {
                            st.pending = true;
                        }
                    }
                    update(&self.merge);
                }
            }
        }
    }

    /// A late account's oldest row is newer than the bottom of the shown
    /// list: fetch its next pages until it reaches the bottom or runs out,
    /// so the shown range has no gap (REQ-SRC-28).
    async fn backfill(&mut self, a: &AccountId, bottom: Option<i64>) {
        let Some(bottom) = bottom else { return };
        loop {
            let st = &self.merge.accounts[a];
            let (Some(oldest), Some(token)) = (st.oldest(), st.next.clone()) else { return };
            if oldest <= bottom {
                return;
            }
            if self.next_page(a, &token).await.is_err() {
                return;
            }
        }
    }

    async fn next_page(&mut self, a: &AccountId, token: &str) -> Result<(), ()> {
        let (Some(src), Some(q)) = (self.source(a), self.plan_for(a).and_then(|p| p.q.clone())) else { return Err(()) };
        self.merge.state(a).pages += 1;
        match src.threads(&q, Some(token), PAGE_SIZE).await {
            Ok(p) => {
                self.merge.page(a, p);
                Ok(())
            }
            Err(e) => {
                self.merge.fail(a, e);
                Err(())
            }
        }
    }

    /// Load more (REQ-SRC-27): page the accounts holding the list back,
    /// repeating until 25 new rows show or every account is exhausted.
    pub async fn load_more(&mut self) -> usize {
        let before: BTreeSet<_> = self.merge.shown().iter().map(|h| h.key()).collect();
        loop {
            let targets = self.merge.load_more_targets();
            if targets.is_empty() {
                break;
            }
            for a in targets {
                let token = self.merge.accounts[&a].next.clone().unwrap_or_default();
                let _ = self.next_page(&a, &token).await;
            }
            let new = self.merge.shown().iter().filter(|h| !before.contains(&h.key())).count();
            if new >= LOAD_MORE_ROWS || self.merge.all_exhausted() {
                break;
            }
        }
        self.merge.shown().iter().filter(|h| !before.contains(&h.key())).count()
    }

    /// Retry one failed account (the error chip's retry action).
    pub async fn retry(&mut self, a: &AccountId) {
        let (Some(p), Some(src)) = (self.plan_for(a).cloned(), self.source(a)) else { return };
        *self.merge.state(a) = Default::default();
        let (_, r) = first_page(p, src, self.local.clone()).await;
        match r {
            Ok(p) => self.merge.page(a, p),
            Err(e) => self.merge.fail(a, e),
        }
    }
}
