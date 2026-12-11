//! Shell handoffs (build-shell-usr): the account filter across relaunch
//! (REQ-TRI-03), sidebar unread counts from the live hub (REQ-TRI-28) and
//! the Ctrl-Tab pane order (10 "Focus", REQ-PRV-10's banner).

use gpui::{px, size, TestAppContext};
use riffle_app::app;
use riffle_app::integration::engine::Hub;
use riffle_app::integration::mirror::mirror;
use riffle_app::integration::runtime;
use riffle_app::keymap::{Keymap, Platform, Preset, Stroke};
use riffle_app::state::fixture::Builder;
use riffle_app::state::layout::{Frame, WindowKind};
use riffle_app::state::mailbox::{Health, Mailbox, View};
use riffle_app::state::session::Session;
use riffle_app::views::main::model::{Pane, Shared, SharedRef, WindowModel};
use riffle_app::views::main::MainView;
use riffle_core::account::{Account, Ownership, ProviderKind};
use riffle_core::class::MailClass;
use riffle_core::ids::AccountId;
use riffle_core::label::Label;
use riffle_core::mail::{Address, Message};
use riffle_rules::{AuthResults, MailItem};
use riffle_triage::{AccountInfo, Triage};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

fn shared_with(mb: Mailbox) -> SharedRef {
    Rc::new(RefCell::new(Shared::new(mb, Keymap::defaults(Platform::Mac, Preset::Riffle))))
}

fn three() -> Builder {
    Builder::default()
        .account("me", "ME", "me@personal.example")
        .account("dev", "DEV", "dev@deverge.example")
        .account("acme", "ACME", "patrick@acme.example")
}

/// A debug selector built at run time (GPUI wants `&'static str`).
fn sel(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn keys(m: &mut WindowModel, seq: &str) {
    for k in seq.split(' ') {
        m.key(Stroke::parse(k).unwrap(), Instant::now());
    }
}

fn accounts_of(m: &WindowModel) -> Vec<String> {
    let s = m.shared.borrow();
    m.rows().iter().map(|r| s.mailbox.thread(&r.thread).unwrap().account_id.to_string()).collect()
}

// ───────────────────────── REQ-TRI-03 ─────────────────────────

/// Selecting one account in the sidebar limits Important, Other and the
/// Screener to it; after quitting (session saved) and relaunching
/// (session loaded into a fresh model) the same filter is active and shown
/// in the toolbar token and the title.
#[test]
fn tri_03_sidebar_account_filter_limits_views_and_survives_relaunch() {
    let mut b = three();
    for a in ["me", "dev", "acme"] {
        b = b
            .thread(a, &format!("{a}-i"), "Ann", "Important", MailClass::Important, &[])
            .thread(a, &format!("{a}-o"), "CI", "Build", MailClass::Notification, &[])
            .thread(a, &format!("{a}-s"), "New", "Hello", MailClass::Important, &[Label::Screener]);
    }
    let shared = shared_with(b.build());
    let mut m = WindowModel::new(shared.clone(), WindowKind::Viewer);
    m.width = 1300.0;
    let dev_row = m.sidebar().iter().position(|(l, v)| l == "DEV" && v.is_none()).expect("DEV account row");
    m.click_sidebar(dev_row);
    assert_eq!(m.filter, vec![AccountId::new("dev")]);
    for v in [View::Important, View::Other, View::Screener] {
        m.go(v.clone());
        let acc = accounts_of(&m);
        assert!(!acc.is_empty(), "{v:?} has DEV mail");
        assert!(acc.iter().all(|a| a == "dev"), "{v:?}: {acc:?}");
    }
    m.go(View::Inbox);
    assert_eq!(m.filter_tokens()[0].0, "● DEV ×");

    // Quit: the session is written; relaunch: read back into a new model.
    let dir = std::env::temp_dir().join(format!("riffle-tri03-{}", std::process::id()));
    let frame = Frame { x: 0.0, y: 0.0, w: 1300.0, h: 800.0 };
    Session { windows: vec![m.saved(frame)] }.save(&dir).unwrap();
    drop(m);
    let back = Session::load(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    let r = WindowModel::restore(shared.clone(), &back.windows[0]);
    assert_eq!(r.filter, vec![AccountId::new("dev")], "same filter active after relaunch");
    assert_eq!(r.filter_tokens()[0].0, "● DEV ×", "shown in the toolbar");
    assert_eq!(r.title(), "Inbox · DEV — Riffle");
    assert!(accounts_of(&r).iter().all(|a| a == "dev"));
    // ⌘0 clears it, and that clearing persists too.
    let mut r = r;
    keys(&mut r, "cmd-0");
    assert!(r.filter.is_empty());
    assert!(r.saved(frame).filter.is_empty());
}

/// The disclosure triangle, not the name, reveals an account's folders.
#[test]
fn tri_03_account_name_filters_and_disclosure_reveals_folders() {
    let mut m = WindowModel::new(shared_with(three().build()), WindowKind::Viewer);
    let dev = m.sidebar().iter().position(|(l, _)| l == "DEV").unwrap();
    m.click_disclosure(dev);
    assert!(m.filter.is_empty(), "the triangle does not filter");
    assert!(m.sidebar().iter().any(|(l, _)| l == "DEV › Sent"));
    m.click_sidebar(dev);
    assert_eq!(m.filter, vec![AccountId::new("dev")]);
}

// ───────────────────────── REQ-TRI-28 ─────────────────────────

const NOW: i64 = 1_765_400_000_000;

fn item(account: &str, thread: &str, from: &str, subject: &str, date: i64) -> MailItem {
    let mut m = Message::fixture(&format!("{thread}-m"), thread, account);
    m.from = Address::new(None, from);
    m.subject = subject.into();
    m.date_ms = date;
    MailItem::new(m)
}

/// 2 unread critical, 7 unread important and 41 unread other threads in a
/// live `riffle_triage::Triage` behind the hub.
fn counts_hub() -> Arc<Hub> {
    let mut t = Triage::with_defaults();
    for (id, short) in [("me", "ME"), ("dev", "DEV")] {
        let info = AccountInfo::new(Account::new(AccountId::new(id), format!("{id}@example.com"), ProviderKind::Gmail, Ownership::Mine), short, "#3b82f6");
        t.add_account(info);
    }
    for i in 0..2 {
        let mut it = item("dev", &format!("c{i}"), "no-reply@accounts.google.com", "Security alert: new sign-in", NOW - i);
        it.auth = AuthResults::dkim_pass("accounts.google.com");
        t.ingest(it, NOW);
    }
    for i in 0..7 {
        let mut it = item("me", &format!("i{i}"), "notifications@github.com", "Review requested", NOW - 100 - i).with_header("X-GitHub-Reason", "review_requested");
        it.auth = AuthResults::dkim_pass("github.com");
        t.ingest(it, NOW);
    }
    for i in 0..41 {
        let mut it = item("dev", &format!("o{i}"), "notifications@github.com", "Run failed: CI", NOW - 1000 - i).with_header("X-GitHub-Reason", "ci_activity");
        it.auth = AuthResults::dkim_pass("github.com");
        t.ingest(it, NOW);
    }
    Hub::new(t)
}

/// The sidebar shows 2 (Critical, in `critical.text`, on the Inbox row), 7
/// and 41 against Inbox, Important and Other from
/// `live_hub() → triage.inbox.sidebar_counts()`, and marking one critical
/// thread done changes 2 to 1 in the next frame.
#[gpui::test]
fn tri_28_sidebar_counts_from_live_hub_and_done_updates_in_one_frame(cx: &mut TestAppContext) {
    let hub = counts_hub();
    runtime::install(hub.clone());
    let shared = shared_with(Mailbox::default());
    mirror(&hub, &mut shared.borrow_mut().mailbox);
    shared.borrow_mut().now_ms = NOW;
    let s2 = shared.clone();
    cx.update(|cx| app::init(cx, s2));
    let s3 = shared.clone();
    let (view, vcx) = cx.add_window_view(move |window, cx| MainView::new(WindowModel::new(s3, WindowKind::Viewer), None, window, cx));
    vcx.simulate_resize(size(px(1300.), px(800.)));
    vcx.run_until_parked();

    let (labels, counts, critical) = view.update(vcx, |v, _| {
        (v.model.sidebar().into_iter().map(|(l, _)| l).collect::<Vec<_>>(), v.model.sidebar_counts(), v.model.sidebar_critical())
    });
    let at = |name: &str| labels.iter().position(|l| l == name).unwrap();
    assert_eq!(critical, 2);
    assert_eq!(counts[at("Important")], Some(7));
    assert_eq!(counts[at("Other")], Some(41));
    assert_eq!(counts[at("Inbox")], Some(9), "Inbox: the band plus Important");
    assert_eq!(counts[at("DEV")], Some(2 + 41), "per account");
    assert_eq!(counts[at("ME")], Some(7));
    // Drawn: the critical count on the Inbox row, the others as counts.
    let inbox = at("Inbox");
    assert!(vcx.debug_bounds(sel(format!("sidebar-critical-{inbox}"))).is_some(), "critical count drawn");
    assert!(vcx.debug_bounds(sel(format!("sidebar-count-{}", at("Important")))).is_some());
    assert!(vcx.debug_bounds(sel(format!("sidebar-count-{}", at("Other")))).is_some());
    let token = view.update(vcx, |v, _| v.current_theme().color("critical.text"));
    assert_ne!(token, view.update(vcx, |v, _| v.current_theme().color("text.secondary")), "critical.text is its own colour");

    // Done on the first critical row: one frame later the sidebar reads 1.
    view.update(vcx, |v, cx| {
        v.model.focus = Pane::List;
        v.model.cursor = 0;
        assert!(v.model.rows()[0].critical_band);
        v.model.run("riffle.done");
        cx.notify();
    });
    vcx.run_until_parked();
    assert_eq!(view.update(vcx, |v, _| v.model.sidebar_critical()), 1);
    assert!(vcx.debug_bounds(sel(format!("sidebar-critical-{inbox}"))).is_some());

    // The window goes first, then the app (GPUI 0.3 quit with a window open).
    vcx.update(|w, _| w.remove_window());
    vcx.run_until_parked();
    runtime::uninstall();
}

/// Without the integration the counts come from the shell's mailbox, with
/// the same split: band rows count only against Inbox.
#[test]
fn tri_28_sidebar_counts_from_shell_mailbox_without_integration() {
    let mut b = three().saved_search("Invoices");
    for i in 0..2 {
        b = b.thread("dev", &format!("c{i}"), "Google", "Alert", MailClass::Critical, &[]);
    }
    for i in 0..3 {
        b = b.thread("me", &format!("i{i}"), "Ann", "Hi", MailClass::Important, &[]);
    }
    b = b.thread("me", "o0", "CI", "Build", MailClass::Notification, &[]);
    let m = WindowModel::new(shared_with(b.build()), WindowKind::Viewer);
    let labels: Vec<String> = m.sidebar().into_iter().map(|(l, _)| l).collect();
    let c = m.sidebar_counts();
    let at = |n: &str| labels.iter().position(|l| l == n).unwrap();
    assert_eq!(m.sidebar_critical(), 2);
    assert_eq!((c[at("Inbox")], c[at("Important")], c[at("Other")]), (Some(5), Some(3), Some(1)));
    assert_eq!(c[at("Searches")], None, "headings carry no count");
}

// ───────────────────────── Ctrl-Tab order ─────────────────────────

/// 10 "Focus": Ctrl-Tab cycles sidebar → list → reader → account banner,
/// so cycling from the list reaches the banner (REQ-PRV-10), and the
/// banner only joins the cycle while one is showing.
#[test]
fn prv_10_ctrl_tab_cycles_sidebar_list_reader_banner() {
    let mb = three().health("acme", Health::AuthExpired).thread("dev", "t", "S", "s", MailClass::Important, &[]).build();
    let mut m = WindowModel::new(shared_with(mb), WindowKind::Viewer);
    m.width = 1300.0;
    m.focus = Pane::Sidebar;
    let mut seen = vec![m.focus];
    for _ in 0..4 {
        keys(&mut m, "ctrl-tab");
        seen.push(m.focus);
    }
    assert_eq!(seen, vec![Pane::Sidebar, Pane::List, Pane::Reader, Pane::Banner, Pane::Sidebar]);
    keys(&mut m, "ctrl-shift-tab");
    assert_eq!(m.focus, Pane::Banner, "backwards wraps to the banner");
    // No banner: it leaves the cycle.
    let mut m = WindowModel::new(shared_with(three().thread("dev", "t", "S", "s", MailClass::Important, &[]).build()), WindowKind::Viewer);
    m.width = 1300.0;
    m.focus = Pane::Reader;
    keys(&mut m, "ctrl-tab");
    assert_eq!(m.focus, Pane::Sidebar);
}
