//! The Screener: REQ-TRI-16, 17, 18, 19, 35, 36, 37.

mod common;
use common::*;
use riffle_core::{Address, Label, MailClass, Message};
use riffle_rules::SenderKey;
use riffle_triage::*;

fn in_any_inbox_list(t: &Triage, k: &ThreadKey, views: &[View]) -> bool {
    views.iter().any(|v| {
        let l = t.inbox.list(v, &AccountFilter::All);
        l.rows.iter().chain(l.band.iter().flat_map(|b| b.rows.iter())).any(|r| &r.key == k)
    })
}

#[test]
fn tri_16_first_time_sender_screened_on_mine_accounts_only_by_default() {
    let mut t = triage();
    let mut g = Gmail::default();
    let plain = |acct: &str, th: &str| msg(acct, th, &format!("{th}-m"), "never.seen@new.example", "Hello there", NOW);

    deliver(&mut t, &mut g, plain(PERSONAL, "p"), NOW);
    drain(&mut t, &mut g, NOW);
    let k = key(PERSONAL, "p");
    assert!(t.inbox.view_threads(&View::Screener, &AccountFilter::All).contains(&k));
    assert!(!in_any_inbox_list(&t, &k, &[View::Important, View::Other]));
    assert!(g.has(PERSONAL, "p-m", &Label::Inbox));
    assert!(g.has(PERSONAL, "p-m", &Label::Screener));

    // Client Workspace, default settings: straight to Important.
    deliver(&mut t, &mut g, plain(CLIENT, "c"), NOW);
    drain(&mut t, &mut g, NOW);
    let k = key(CLIENT, "c");
    assert!(t.inbox.view_threads(&View::Important, &AccountFilter::All).contains(&k));
    assert!(!t.inbox.view_threads(&View::Screener, &AccountFilter::All).contains(&k));
    assert!(!g.has(CLIENT, "c-m", &Label::Screener));
    // Administered Workspace defaults off too.
    assert!(!t.inbox.account(&DEVERGE.into()).unwrap().account.screener_on);

    // Turn the Screener on for the client account: the next one is screened.
    t.inbox.account_mut(&CLIENT.into()).unwrap().account.screener_on = true;
    let next = msg(CLIENT, "c2", "c2-m", "another.stranger@new.example", "Hi", NOW);
    deliver(&mut t, &mut g, next, NOW);
    assert!(t.inbox.view_threads(&View::Screener, &AccountFilter::All).contains(&key(CLIENT, "c2")));
}

fn sent(acct: &str, id: &str, thread: &str, to: &[&str], date: i64) -> Message {
    let mut m = Message::fixture(id, thread, acct);
    m.labels = [Label::Sent].into_iter().collect();
    m.from = Address::new(None, "patrick@gmail.example");
    m.to = to.iter().map(|a| Address::new(None, a)).collect();
    m.date_ms = date;
    m
}

fn received(acct: &str, id: &str, thread: &str, from: &str, labels: &[Label], date: i64) -> Message {
    let mut m = Message::fixture(id, thread, acct);
    m.labels = labels.iter().cloned().collect();
    m.from = Address::new(None, from);
    m.date_ms = date;
    m
}

#[test]
fn tri_17_sent_recipients_from_24_months_are_screened_in() {
    let mut t = triage();
    let mut g = Gmail::default();
    let recipients: Vec<String> = (0..50).map(|i| format!("contact{i}@people.example")).collect();
    let mut history = vec![];
    for (i, r) in recipients.iter().enumerate() {
        history.push(sent(PERSONAL, &format!("s{i}"), &format!("st{i}"), &[r], NOW - (i as i64 + 1) * 10 * DAY));
    }
    // Older than 24 months: not seeded.
    history.push(sent(PERSONAL, "old", "old", &["ancient@people.example"], NOW - 800 * DAY));
    let seeded = t.connect_account(&PERSONAL.into(), &history, vec![], &["patrick@gmail.example".into()], NOW);
    assert_eq!(seeded, 50);
    for (i, r) in recipients.iter().enumerate() {
        let out = deliver(&mut t, &mut g, msg(PERSONAL, &format!("n{i}"), &format!("n{i}-m"), r, "Hi again", NOW), NOW);
        assert!(!out.screened, "{r} was screened");
        assert!(!t.inbox.in_screener(&out.key));
    }
    let out = deliver(&mut t, &mut g, msg(PERSONAL, "anc", "anc-m", "ancient@people.example", "Long time", NOW), NOW);
    assert!(out.screened);
}

#[test]
fn tri_36_seeding_includes_senders_read_starred_or_replied_to() {
    let mut t = triage();
    let mut g = Gmail::default();
    let history = vec![
        received(PERSONAL, "v", "vt", "alerts@vercel.com", &[], NOW - 30 * DAY), // read (no UNREAD)
        received(PERSONAL, "x", "xt", "billing@xero.com", &[Label::Unread, Label::Starred], NOW - 60 * DAY),
        received(PERSONAL, "j", "jt", "jane@client.example", &[Label::Unread], NOW - 90 * DAY),
        sent(PERSONAL, "jr", "jt", &["someone-else@cc.example"], NOW - 89 * DAY), // the reply in Jane's thread
        received(PERSONAL, "u", "ut", "ignored@unread.example", &[Label::Unread, Label::Inbox], NOW - 10 * DAY),
    ];
    t.connect_account(&PERSONAL.into(), &history, vec![], &["patrick@gmail.example".into()], NOW);
    for (i, from) in ["alerts@vercel.com", "billing@xero.com", "jane@client.example"].into_iter().enumerate() {
        let out = deliver(&mut t, &mut g, msg(PERSONAL, &format!("t{i}"), &format!("t{i}-m"), from, "New", NOW), NOW);
        assert!(!out.screened, "{from} should be seeded");
    }
    let out = deliver(&mut t, &mut g, msg(PERSONAL, "tu", "tu-m", "ignored@unread.example", "New", NOW), NOW);
    assert!(out.screened, "an unread, unstarred, unreplied sender is not seeded");
}

#[test]
fn tri_37_mail_in_the_inbox_at_connection_is_never_screened() {
    let mut t = triage();
    let mut g = Gmail::default();
    let existing: Vec<_> = (0..30)
        .map(|i| {
            let it = msg(PERSONAL, &format!("e{i}"), &format!("e{i}-m"), &format!("sender{i}@unknown.example"), "Existing", NOW - i * MIN);
            g.deliver(&it.message);
            it
        })
        .collect();
    t.connect_account(&PERSONAL.into(), &[], existing, &[], NOW);
    drain(&mut t, &mut g, NOW);
    let mut placed = 0;
    for i in 0..30 {
        let k = key(PERSONAL, &format!("e{i}"));
        assert!(!t.inbox.in_screener(&k));
        assert!(!g.has(PERSONAL, &format!("e{i}-m"), &Label::Screener));
        if in_any_inbox_list(&t, &k, &[View::Important, View::Other]) {
            placed += 1;
        }
    }
    assert_eq!(placed, 30);
    assert!(t.inbox.view_threads(&View::Screener, &AccountFilter::All).is_empty());
}

#[test]
fn tri_18_critical_from_a_new_sender_bypasses_the_screener_with_a_marker() {
    let mut t = triage();
    let mut g = Gmail::default();
    let env = msg(PERSONAL, "ds", "ds-m", "dse_na2@docusign.net", "Please DocuSign: Contract", NOW).dkim("docusign.net");
    let out = deliver(&mut t, &mut g, env, NOW);
    assert_eq!(out.class, MailClass::Critical);
    let k = key(PERSONAL, "ds");
    let band = t.list().band.unwrap();
    let row = band.rows.iter().find(|r| r.key == k).expect("in the Critical band");
    assert!(row.markers.new_sender);
    assert!(!t.inbox.view_threads(&View::Screener, &AccountFilter::All).contains(&k));
    drain(&mut t, &mut g, NOW);
    assert!(!g.has(PERSONAL, "ds-m", &Label::Screener));
    // A known sender's critical mail carries no marker.
    t.screener.account_mut(&PERSONAL.into()).screened_in.insert(SenderKey::Address("no-reply@accounts.google.com".into()));
    deliver(&mut t, &mut g, critical(PERSONAL, "g", NOW), NOW);
    assert!(!t.inbox.row(&key(PERSONAL, "g")).markers.new_sender);
}

#[test]
fn tri_19_screen_in_moves_mail_to_the_chosen_class_and_screen_out_removes_it() {
    let mut t = triage();
    let mut g = Gmail::default();
    let from_a = |th: &str, d| msg(PERSONAL, th, &format!("{th}-m"), "updates@newtool.example", "Your weekly update", d);
    deliver(&mut t, &mut g, from_a("a1", NOW - 2 * MIN), NOW);
    deliver(&mut t, &mut g, from_a("a2", NOW - MIN), NOW);
    let sender = SenderKey::Address("updates@newtool.example".into());
    assert_eq!(t.waiting_from(&PERSONAL.into(), &sender).len(), 2);
    t.screen_in(&PERSONAL.into(), &sender, MailClass::Notification, NOW);
    drain(&mut t, &mut g, NOW);
    let notif = t.inbox.view_threads(&View::OtherNotifications, &AccountFilter::All);
    for th in ["a1", "a2"] {
        assert!(notif.contains(&key(PERSONAL, th)), "{th} in Other › Notifications");
        assert!(!g.has(PERSONAL, &format!("{th}-m"), &Label::Screener));
        assert!(g.has(PERSONAL, &format!("{th}-m"), &Label::Class(MailClass::Notification)));
    }
    let out = deliver(&mut t, &mut g, from_a("a3", NOW), NOW);
    assert!(!out.screened);
    assert_eq!(out.class, MailClass::Notification);
    assert!(t.inbox.view_threads(&View::OtherNotifications, &AccountFilter::All).contains(&key(PERSONAL, "a3")));

    // Screen out a sender with three waiting messages.
    let from_b = |th: &str, d| msg(PERSONAL, th, &format!("{th}-m"), "growth@spammy.example", "Quick question", d);
    for (i, th) in ["b1", "b2", "b3"].into_iter().enumerate() {
        deliver(&mut t, &mut g, from_b(th, NOW - i as i64), NOW);
    }
    let sender = SenderKey::Address("growth@spammy.example".into());
    t.screen_out(&PERSONAL.into(), &sender, NOW);
    drain(&mut t, &mut g, NOW);
    for th in ["b1", "b2", "b3"] {
        assert!(!g.has(PERSONAL, &format!("{th}-m"), &Label::Inbox));
        assert!(g.has(PERSONAL, &format!("{th}-m"), &Label::ScreenedOut));
    }
    // A fourth message later: never in an inbox view, listed in Screened Out.
    deliver(&mut t, &mut g, from_b("b4", NOW + MIN), NOW);
    drain(&mut t, &mut g, NOW);
    let k = key(PERSONAL, "b4");
    assert!(!in_any_inbox_list(&t, &k, &[View::Important, View::Other, View::OtherNotifications, View::OtherMarketing, View::Screener]));
    assert!(t.inbox.view_threads(&View::ScreenedOut, &AccountFilter::All).contains(&k));
    assert!(!g.has(PERSONAL, "b4-m", &Label::Inbox));
}

#[test]
fn tri_35_recognised_machine_mail_bypasses_the_screener() {
    let mut t = triage();
    let mut g = Gmail::default();
    t.connect_account(&PERSONAL.into(), &[], vec![], &[], NOW);
    let gh = msg(PERSONAL, "gh", "gh-m", "notifications@github.com", "[acme/api] Review requested #812", NOW)
        .h("X-GitHub-Reason", "review_requested")
        .dkim("github.com");
    let out = deliver(&mut t, &mut g, gh, NOW);
    drain(&mut t, &mut g, NOW);
    assert!(!out.screened);
    assert!(t.inbox.view_threads(&View::Important, &AccountFilter::All).contains(&key(PERSONAL, "gh")));
    assert!(!t.inbox.view_threads(&View::Screener, &AccountFilter::All).contains(&key(PERSONAL, "gh")));
    assert!(!g.has(PERSONAL, "gh-m", &Label::Screener));
    // The same holds for a user rule (stage 2): a rule-matched first-time sender.
    t.pipeline
        .push_rule(&riffle_rules::UserRule::class_rule(
            "r",
            vec![riffle_rules::Condition::From { pattern: "*@vendor.example".into() }],
            MailClass::Notification,
        ))
        .unwrap();
    let out = deliver(&mut t, &mut g, msg(PERSONAL, "v", "v-m", "billing@vendor.example", "Statement", NOW), NOW);
    assert!(!out.screened);
}
