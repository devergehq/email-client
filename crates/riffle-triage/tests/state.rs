//! Riffle state storage per account: REQ-TRI-47 (and the label side of
//! REQ-TRI-14).

mod common;
use common::*;
use riffle_core::{Label, MailClass, StateStorage, TriageAction};
use riffle_rules::SenderKey;
use riffle_triage::*;

fn class_labels(g: &Gmail, a: &str, id: &str) -> Vec<Label> {
    g.get(a, id).into_iter().filter(|l| matches!(l, Label::Class(_))).collect()
}

#[test]
fn tri_14_exactly_one_class_label_on_the_provider_and_none_for_local_only() {
    let mut t = triage();
    let mut g = Gmail::default();
    // A message that arrives carrying a stale class label from another device.
    deliver(&mut t, &mut g, notification(DEVERGE, "d", NOW).label(Label::Class(MailClass::Marketing)), NOW);
    deliver(&mut t, &mut g, important(PERSONAL, "p", NOW), NOW);
    deliver(&mut t, &mut g, important(CLIENT, "c", NOW), NOW);
    drain(&mut t, &mut g, NOW);
    assert_eq!(class_labels(&g, DEVERGE, "d-m"), vec![Label::Class(MailClass::Notification)]);
    assert_eq!(class_labels(&g, PERSONAL, "p-m"), vec![Label::Class(MailClass::Important)]);
    t.reclassify(&key(DEVERGE, "d"), MailClass::Critical, false, NOW);
    drain(&mut t, &mut g, NOW);
    assert_eq!(class_labels(&g, DEVERGE, "d-m"), vec![Label::Class(MailClass::Critical)]);
    // Local only: the class lives in Riffle, not on the provider.
    assert!(class_labels(&g, CLIENT, "c-m").is_empty());
    assert_eq!(t.inbox.thread_class(&key(CLIENT, "c")), Some(MailClass::Important));
    assert!(g.labels_list(CLIENT).iter().all(|l| !l.starts_with("riffle/")));
}

#[test]
fn tri_47_local_only_account_gets_no_riffle_labels_or_state_and_survives_restart() {
    let mut t = triage();
    let mut g = Gmail::default();
    let client = t.inbox.account(&CLIENT.into()).unwrap();
    assert_eq!(client.account.state_storage, StateStorage::LocalOnly, "client Workspace defaults to Local only");
    assert!(client.local_only());
    assert_eq!(t.inbox.account(&PERSONAL.into()).unwrap().account.state_storage, StateStorage::OnAccount);

    t.inbox.account_mut(&CLIENT.into()).unwrap().account.screener_on = true;
    deliver(&mut t, &mut g, important(CLIENT, "cls", NOW - 4 * MIN), NOW); // classified
    deliver(&mut t, &mut g, msg(CLIENT, "scr", "scr-m", "new@stranger.example", "Hi", NOW - 3 * MIN), NOW); // screened
    deliver(&mut t, &mut g, important(CLIENT, "snz", NOW - 2 * MIN), NOW);
    deliver(&mut t, &mut g, important(CLIENT, "mut", NOW - MIN), NOW);
    deliver(&mut t, &mut g, msg(CLIENT, "out", "out-m", "spam@stranger2.example", "Buy", NOW), NOW);
    t.snooze(&key(CLIENT, "snz"), SnoozePreset::Custom(NOW + DAY), NOW);
    t.act(TriageAction::Mute, &[key(CLIENT, "mut")], NOW);
    t.screen_out(&CLIENT.into(), &SenderKey::Address("spam@stranger2.example".into()), NOW);
    t.reclassify(&key(CLIENT, "cls"), MailClass::Critical, false, NOW);
    drain(&mut t, &mut g, NOW);

    assert!(g.labels_list(CLIENT).iter().all(|l| !l.starts_with("riffle/")), "{:?}", g.labels_list(CLIENT));
    assert!(t.state_record(&CLIENT.into()).is_none(), "no riffle/state message for a Local-only account");
    assert!(t.state_record(&PERSONAL.into()).is_some());
    // The user's own triage still reaches the provider.
    assert!(!g.has(CLIENT, "snz-m", &Label::Inbox));
    assert!(!g.has(CLIENT, "mut-m", &Label::Inbox));
    assert!(!g.has(CLIENT, "out-m", &Label::Inbox));
    assert!(g.has(CLIENT, "scr-m", &Label::Inbox));

    // Restart: a new process restores the state file, then hydrates the
    // cached mail as the provider has it.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("triage.json");
    t.save(&path).unwrap();
    let mut r = triage();
    r.inbox.account_mut(&CLIENT.into()).unwrap().account.screener_on = true;
    r.load(&path).unwrap();
    for (th, id, from) in [
        ("cls", "cls-m", "notifications@github.com"),
        ("scr", "scr-m", "new@stranger.example"),
        ("snz", "snz-m", "notifications@github.com"),
        ("mut", "mut-m", "notifications@github.com"),
        ("out", "out-m", "spam@stranger2.example"),
    ] {
        let mut it = msg(CLIENT, th, id, from, "x", NOW);
        if from == "notifications@github.com" {
            it = it.h("X-GitHub-Reason", "review_requested").dkim("github.com");
        }
        it.message.labels = g.get(CLIENT, id);
        r.hydrate(it);
    }
    assert_eq!(r.inbox.thread_class(&key(CLIENT, "cls")), Some(MailClass::Critical), "thread override restored");
    assert!(r.inbox.view_threads(&View::Screener, &AccountFilter::All).contains(&key(CLIENT, "scr")));
    assert!(r.inbox.view_threads(&View::Snoozed, &AccountFilter::All).contains(&key(CLIENT, "snz")));
    assert_eq!(r.snoozes.get(&key(CLIENT, "snz")), Some(NOW + DAY));
    assert!(r.inbox.view_threads(&View::Muted, &AccountFilter::All).contains(&key(CLIENT, "mut")));
    assert!(r.inbox.view_threads(&View::ScreenedOut, &AccountFilter::All).contains(&key(CLIENT, "out")));
    // and future mail from the screened-out sender is still kept out
    let later = msg(CLIENT, "out2", "out2-m", "spam@stranger2.example", "Again", NOW + MIN);
    g.deliver(&later.message);
    r.ingest(later, NOW + MIN);
    assert!(r.inbox.view_threads(&View::ScreenedOut, &AccountFilter::All).contains(&key(CLIENT, "out2")));
}

#[test]
fn remove_account_drops_its_threads_and_keeps_the_others() {
    let mut t = triage();
    let mut g = Gmail::default();
    deliver(&mut t, &mut g, important(DEVERGE, "d", NOW), NOW);
    deliver(&mut t, &mut g, important(PERSONAL, "p", NOW), NOW);
    assert!(t.inbox.thread_class(&key(DEVERGE, "d")).is_some());
    let gone = t.remove_account(&riffle_core::AccountId::new(DEVERGE)).expect("was there");
    assert_eq!(gone.account.id.as_str(), DEVERGE);
    assert!(t.inbox.account(&riffle_core::AccountId::new(DEVERGE)).is_none());
    assert_eq!(t.inbox.thread_class(&key(DEVERGE, "d")), None, "its threads are gone");
    assert_eq!(t.inbox.thread_class(&key(PERSONAL, "p")), Some(MailClass::Important), "others stay");
    assert!(t.inbox.thread_keys().all(|k| k.account.as_str() != DEVERGE));
}
