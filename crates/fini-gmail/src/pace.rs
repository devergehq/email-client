//! Client-side pacing of Gmail API calls (REQ-PRV-39).
//!
//! Gmail allows 250 quota units per user per second and answers anything faster with
//! `429`. Fini paces itself instead of reacting: every call of one account draws its
//! documented quota cost from one token bucket that refills at [`DEFAULT_UNITS_PER_SEC`]
//! (60 % of the quota), so the account stays under the limit without ever seeing a 429.
//!
//! Two priorities share the bucket. [`Priority::Interactive`] (the default: anything the
//! user is waiting on, and new mail) is served first. [`Priority::Backfill`] (old mail
//! loading in the background) waits while any interactive call is queued, and leaves
//! [`BACKFILL_RESERVE`] of the bucket for the next interactive call, so a backfill never
//! makes an opened message wait for its body. Run work at backfill priority with
//! [`with_priority`].
//!
//! A `429` with `Retry-After` stops every call of the account for that long
//! ([`Pacer::hold_for`]).
//!
//! Time is `tokio::time`, so tests pause and advance it.

use std::collections::VecDeque;
use std::future::Future;
use std::sync::Mutex;
use tokio::time::{Duration, Instant};

/// Gmail's per-user quota (units a second).
pub const GMAIL_QUOTA_UNITS_PER_SEC: u32 = 250;
/// Fini's budget: 60 % of the quota.
pub const DEFAULT_UNITS_PER_SEC: u32 = GMAIL_QUOTA_UNITS_PER_SEC * 60 / 100;
/// Share of the bucket a backfill call may not use: kept for interactive calls.
pub const BACKFILL_RESERVE: f64 = 0.3;
/// The bucket holds this many seconds of budget (the largest burst).
pub const BURST_SECS: f64 = 0.5;
/// How long the bucket stops after a 429 that named no `Retry-After`.
pub const DEFAULT_HOLD_MS: u64 = 1_000;

/// Which queue a call waits in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    /// The user is waiting, or it is new mail. Served first.
    Interactive,
    /// Old mail loading in the background.
    Backfill,
}

tokio::task_local! {
    static PRIORITY: Priority;
}

/// Run `f` with every Gmail call inside it at priority `p`.
pub async fn with_priority<F: Future>(p: Priority, f: F) -> F::Output {
    PRIORITY.scope(p, f).await
}

/// The priority of the running task ([`Priority::Interactive`] unless set).
pub fn current_priority() -> Priority {
    PRIORITY.try_with(|p| *p).unwrap_or(Priority::Interactive)
}

/// Gmail's documented quota cost of one request (developers.google.com/gmail/api/reference/quota).
/// `path` is relative to `/gmail/v1/users/me/`.
pub fn units_for(method: &str, path: &str) -> u32 {
    let parts: Vec<&str> = path.split('/').collect();
    match (method, parts.as_slice()) {
        ("GET", ["profile"]) => 1,
        ("GET", ["labels", ..]) => 1,
        ("POST", ["labels"]) | ("PUT" | "PATCH", ["labels", _]) | ("DELETE", ["labels", _]) => 5,
        ("GET", ["messages"]) => 5,
        ("POST", ["messages", "batchModify"]) => 50,
        ("POST", ["messages", "batchDelete"]) => 50,
        ("POST", ["messages"]) | ("POST", ["messages", "import"]) => 25,
        ("POST", ["messages", "send"]) => 100,
        ("GET", ["messages", _]) => 5,
        ("GET", ["messages", _, "attachments", _]) => 5,
        ("POST", ["messages", _, "modify" | "trash" | "untrash"]) => 5,
        ("GET", ["history"]) => 2,
        ("GET", ["threads"]) | ("GET", ["threads", _]) => 10,
        ("GET", ["drafts"]) | ("GET", ["drafts", _]) => 5,
        ("POST", ["drafts"]) | ("DELETE", ["drafts", _]) => 10,
        ("PUT", ["drafts", _]) => 15,
        ("POST", ["drafts", "send"]) => 100,
        ("GET", ["settings", ..]) => 1,
        _ => 5,
    }
}

/// Calls and quota units spent in the last minute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub calls: u32,
    pub units: u32,
}

struct State {
    tokens: f64,
    last: Instant,
    hold_until: Option<Instant>,
    /// Interactive calls waiting for tokens.
    interactive_waiting: usize,
    /// (when, units) of every call in the last minute.
    recent: VecDeque<(Instant, u32)>,
    total_calls: u64,
    total_units: u64,
}

/// One account's token bucket. Shared by every call the account's provider makes.
pub struct Pacer {
    /// Units a second; `0` paces nothing (a local mock has no quota).
    rate: u32,
    capacity: f64,
    state: Mutex<State>,
}

impl Pacer {
    /// A bucket refilling at `units_per_sec`, holding half a second's worth: any one
    /// second then spends at most 1.5 × the rate (225 of Gmail's 250 at the default).
    /// `0` is unpaced.
    pub fn new(units_per_sec: u32) -> Self {
        let capacity = units_per_sec as f64 * BURST_SECS;
        Pacer {
            rate: units_per_sec,
            capacity,
            state: Mutex::new(State {
                tokens: capacity,
                last: Instant::now(),
                hold_until: None,
                interactive_waiting: 0,
                recent: VecDeque::new(),
                total_calls: 0,
                total_units: 0,
            }),
        }
    }

    pub fn units_per_sec(&self) -> u32 {
        self.rate
    }

    fn refill(&self, s: &mut State, now: Instant) {
        let dt = now.saturating_duration_since(s.last).as_secs_f64();
        s.tokens = (s.tokens + dt * self.rate as f64).min(self.capacity);
        s.last = now;
    }

    fn record(s: &mut State, now: Instant, units: u32) {
        s.recent.push_back((now, units));
        s.total_calls += 1;
        s.total_units += units as u64;
        while s.recent.front().is_some_and(|(t, _)| now.saturating_duration_since(*t) >= Duration::from_secs(60)) {
            s.recent.pop_front();
        }
    }

    /// Wait until a call costing `units` may go, at the running task's priority.
    pub async fn acquire(&self, units: u32) {
        self.acquire_at(units, current_priority()).await
    }

    /// Wait until a call costing `units` may go at priority `p`.
    pub async fn acquire_at(&self, units: u32, p: Priority) {
        let interactive = p == Priority::Interactive;
        // Counts this call among the waiting interactive calls until it returns or is
        // dropped mid-wait (a cancelled search), so backfill never waits for a ghost.
        struct Waiting<'a>(&'a Pacer, bool);
        impl Drop for Waiting<'_> {
            fn drop(&mut self) {
                if self.1 {
                    self.0.state.lock().unwrap().interactive_waiting -= 1;
                }
            }
        }
        let mut queued = Waiting(self, false);
        loop {
            let wait = {
                let mut s = self.state.lock().unwrap();
                let now = Instant::now();
                self.refill(&mut s, now);
                let held = s.hold_until.filter(|h| *h > now);
                let cost = (units as f64).min(self.capacity);
                let wait = if let Some(h) = held {
                    Some(h - now)
                } else if self.rate == 0 {
                    None
                } else if interactive {
                    (s.tokens < cost).then(|| Duration::from_secs_f64((cost - s.tokens) / self.rate as f64))
                } else {
                    let need = cost + self.capacity * BACKFILL_RESERVE;
                    if s.interactive_waiting > 0 {
                        Some(Duration::from_millis(10))
                    } else {
                        (s.tokens < need).then(|| Duration::from_secs_f64((need - s.tokens) / self.rate as f64))
                    }
                };
                match wait {
                    None => {
                        if self.rate > 0 {
                            s.tokens -= cost;
                        }
                        if queued.1 {
                            s.interactive_waiting -= 1;
                            queued.1 = false;
                        }
                        Self::record(&mut s, now, units);
                        return;
                    }
                    Some(w) => {
                        if interactive && !queued.1 {
                            queued.1 = true;
                            s.interactive_waiting += 1;
                        }
                        w
                    }
                }
            };
            tokio::time::sleep(wait.max(Duration::from_millis(1))).await;
        }
    }

    /// Stop every call for `ms` (a 429's `Retry-After`) and empty the bucket.
    pub fn hold_for(&self, ms: u64) {
        let mut s = self.state.lock().unwrap();
        let until = Instant::now() + Duration::from_millis(ms);
        s.hold_until = Some(s.hold_until.map_or(until, |h| h.max(until)));
        s.tokens = 0.0;
        s.last = until;
    }

    /// Calls and units in the last minute.
    pub fn usage(&self) -> Usage {
        let mut s = self.state.lock().unwrap();
        let now = Instant::now();
        while s.recent.front().is_some_and(|(t, _)| now.saturating_duration_since(*t) >= Duration::from_secs(60)) {
            s.recent.pop_front();
        }
        Usage { calls: s.recent.len() as u32, units: s.recent.iter().map(|(_, u)| *u).sum() }
    }

    /// Calls and units since the bucket was made.
    pub fn totals(&self) -> (u64, u64) {
        let s = self.state.lock().unwrap();
        (s.total_calls, s.total_units)
    }
}

impl Default for Pacer {
    fn default() -> Self {
        Pacer::new(DEFAULT_UNITS_PER_SEC)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn prv_39_costs_follow_gmail_quota_table() {
        assert_eq!(units_for("GET", "messages/abc"), 5);
        assert_eq!(units_for("GET", "messages"), 5);
        assert_eq!(units_for("GET", "history"), 2);
        assert_eq!(units_for("GET", "labels"), 1);
        assert_eq!(units_for("POST", "messages/batchModify"), 50);
        assert_eq!(units_for("GET", "profile"), 1);
        assert_eq!(units_for("GET", "threads/t1"), 10);
        assert_eq!(units_for("GET", "messages/m/attachments/a"), 5);
    }

    #[tokio::test(start_paused = true)]
    async fn prv_39_rate_stays_under_budget() {
        let p = Pacer::new(150);
        let t0 = Instant::now();
        for _ in 0..300 {
            p.acquire_at(5, Priority::Interactive).await;
        }
        // 1,500 units at 150/s after a half-second (75-unit) burst: at least 9.5 s.
        let secs = t0.elapsed().as_secs_f64();
        assert!(secs >= 9.4, "{secs}");
        let rate = 1500.0 / secs;
        assert!(rate <= 150.0 * 1.12, "{rate} units/s");
        assert_eq!(p.usage(), Usage { calls: 300, units: 1500 });
    }

    #[tokio::test(start_paused = true)]
    async fn prv_39_interactive_goes_ahead_of_backfill() {
        let p = Arc::new(Pacer::new(150));
        let order = Arc::new(Mutex::new(Vec::new()));
        let mut tasks = vec![];
        for i in 0..40 {
            let (p, order) = (p.clone(), order.clone());
            tasks.push(tokio::spawn(async move {
                with_priority(Priority::Backfill, async {
                    p.acquire(5).await;
                })
                .await;
                order.lock().unwrap().push(format!("b{i}"));
            }));
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        let started = Instant::now();
        let (p2, order2) = (p.clone(), order.clone());
        let interactive = tokio::spawn(async move {
            p2.acquire(5).await;
            order2.lock().unwrap().push("i".into());
        });
        interactive.await.unwrap();
        // The interactive call waited at most the time to refill its own 5 units.
        assert!(started.elapsed() <= Duration::from_millis(100), "{:?}", started.elapsed());
        for t in tasks {
            t.await.unwrap();
        }
        let o = order.lock().unwrap();
        let pos = o.iter().position(|x| x == "i").unwrap();
        assert!(pos < o.len() - 1, "backfill calls still queued when interactive went: {o:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn prv_39_a_cancelled_interactive_wait_does_not_stall_backfill() {
        let p = Arc::new(Pacer::new(150));
        p.acquire_at(75, Priority::Interactive).await; // drain the bucket
        let p2 = p.clone();
        let waiting = tokio::spawn(async move { p2.acquire_at(75, Priority::Interactive).await });
        tokio::time::sleep(Duration::from_millis(10)).await;
        waiting.abort();
        let _ = waiting.await;
        let t0 = Instant::now();
        p.acquire_at(5, Priority::Backfill).await;
        assert!(t0.elapsed() < Duration::from_secs(2), "backfill stalled: {:?}", t0.elapsed());
    }

    #[tokio::test(start_paused = true)]
    async fn prv_39_hold_stops_every_call() {
        let p = Pacer::new(150);
        p.hold_for(3_000);
        let t0 = Instant::now();
        p.acquire(1).await;
        assert!(t0.elapsed() >= Duration::from_secs(3));
    }

    #[tokio::test(start_paused = true)]
    async fn unpaced_bucket_never_waits_but_still_counts() {
        let p = Pacer::new(0);
        let t0 = Instant::now();
        for _ in 0..1000 {
            p.acquire(50).await;
        }
        assert_eq!(t0.elapsed(), Duration::ZERO);
        assert_eq!(p.usage().units, 50_000);
    }
}
