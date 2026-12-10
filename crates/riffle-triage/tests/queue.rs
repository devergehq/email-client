//! Optimistic queue, retry, revert and bulk batching: REQ-TRI-24, REQ-TRI-34.

mod common;
use common::*;
use riffle_core::{Label, TriageAction};
use riffle_triage::*;

#[test]
fn tri_24_offline_actions_apply_at_once_wait_and_drain_on_reconnect() {
    let mut t = triage();
    let mut g = Gmail::default();
    for i in 0..6 {
        deliver(&mut t, &mut g, important(DEVERGE, &format!("t{i}"), NOW - i * MIN), NOW);
    }
    drain(&mut t, &mut g, NOW);
    g.offline = true;
    let five: Vec<ThreadKey> = (0..5).map(|i| key(DEVERGE, &format!("t{i}"))).collect();
    for k in &five {
        t.act(TriageAction::Done, std::slice::from_ref(k), NOW);
    }
    assert_eq!(t.display_order(), vec![key(DEVERGE, "t5")], "removed at once");
    let r = t.sync_queue(NOW, &mut g, 50);
    assert!(r.offline);
    assert_eq!(t.queue.waiting_text().as_deref(), Some("5 changes waiting"));
    for i in 0..5 {
        assert!(g.has(DEVERGE, &format!("t{i}-m"), &Label::Inbox), "nothing reached Gmail while offline");
    }
    g.offline = false;
    drain(&mut t, &mut g, NOW + 1000);
    assert_eq!(t.queue.waiting_text(), None);
    for i in 0..5 {
        assert!(!g.has(DEVERGE, &format!("t{i}-m"), &Label::Inbox), "t{i} done in Gmail");
    }
}

#[test]
fn tri_24_transient_failures_retry_and_a_403_reverts_with_a_banner() {
    let mut t = triage();
    let mut g = Gmail::default();
    deliver(&mut t, &mut g, important(DEVERGE, "ok", NOW - MIN), NOW);
    deliver(&mut t, &mut g, important(DEVERGE, "no", NOW), NOW);
    drain(&mut t, &mut g, NOW);

    // A 503 then success: retried after backoff, applied once.
    g.script.push_back(Err(ProviderError::Transient("503".into())));
    t.act(TriageAction::Done, &[key(DEVERGE, "ok")], NOW);
    let r = t.sync_queue(NOW, &mut g, 10);
    assert_eq!(r.retried, 1);
    assert!(g.has(DEVERGE, "ok-m", &Label::Inbox));
    assert_eq!(t.sync_queue(NOW + 10, &mut g, 10).calls, 0, "waits for its backoff");
    drain(&mut t, &mut g, NOW);
    assert!(!g.has(DEVERGE, "ok-m", &Label::Inbox));
    assert!(t.banners.is_empty());

    // A forced 403: the row comes back and an error banner shows.
    g.forbidden.insert("no-m".into());
    t.act(TriageAction::Done, &[key(DEVERGE, "no")], NOW);
    assert!(!t.display_order().contains(&key(DEVERGE, "no")));
    drain(&mut t, &mut g, NOW);
    assert!(t.display_order().contains(&key(DEVERGE, "no")), "reverted");
    assert_eq!(t.banners, vec!["Couldn't apply Done to 1 thread: the server refused it (403)".to_string()]);
    assert!(g.has(DEVERGE, "no-m", &Label::Inbox));
    assert_eq!(t.queue.waiting_text(), None);
}

#[test]
fn tri_34_bulk_done_of_3000_threads_batches_retries_429_and_reports_progress() {
    let mut t = triage();
    let mut g = Gmail::default();
    for i in 0..3000 {
        deliver(&mut t, &mut g, marketing(DEVERGE, &format!("m{i}"), NOW - i), NOW);
    }
    let mut now = drain(&mut t, &mut g, NOW);
    t.go_to(GoTo::Other);
    t.go_to(GoTo::Other);
    t.go_to(GoTo::Other);
    let c = t.prepare_mark_all_done(false);
    assert_eq!(c.threads.len(), 3000);
    t.confirm_mark_all_done(c, now);
    let calls_before = g.calls;
    g.rate_limit_every = Some(2);
    let mut seen = vec![];
    let mut rate_limited = 0;
    for _ in 0..1000 {
        if t.queue.is_idle() {
            break;
        }
        if let Some(p) = t.queue.progress().first() {
            seen.push((p.applied, p.total));
        }
        if let Some(due) = t.queue.next_due_ms() {
            now = now.max(due);
        }
        rate_limited += t.sync_queue(now, &mut g, 1).rate_limited;
    }
    assert!(t.queue.is_idle(), "every batch applied in the end");
    assert!(rate_limited > 0, "the mock did return 429s");
    assert!(g.max_ids_in_a_call <= 1000);
    assert_eq!(g.calls - calls_before, 3 + rate_limited, "three batches of 1,000, each 429 retried once");
    assert!(seen.windows(2).all(|w| w[0].0 <= w[1].0), "progress only moves forward");
    assert!(seen.iter().all(|(_, total)| *total == 3000));
    assert!(seen.iter().any(|(a, _)| *a == 1000) && seen.iter().any(|(a, _)| *a == 2000), "{seen:?}");
    for i in 0..3000 {
        assert!(!g.has(DEVERGE, &format!("m{i}-m"), &Label::Inbox));
    }
    assert!(t.banners.is_empty());
}
