//! Design-conformance capture (`scripts/design-diff.sh`): open one window at a
//! design frame's size with the design's own content, screenshot it by window
//! number, and quit. Driven by environment variables so the product binary is
//! the thing captured:
//!
//! - `FINI_CAPTURE=<out.png>` turns capture mode on.
//! - `FINI_SCENE=<name>` picks the scene (default `inbox`).
//! - `FINI_APPEARANCE=light|dark` (default `light`).

use crate::state::fixture::Builder;
use crate::state::layout::{Frame, WindowKind};
use crate::state::mailbox::Mailbox;
use crate::theme::ThemeMode;
use crate::views::main::model::{SharedRef, WindowModel};
use gpui::App;
use fini_core::class::MailClass;
use std::path::PathBuf;
use std::time::Duration;

/// What to capture, from the environment. `None` outside capture mode.
#[derive(Debug, Clone)]
pub struct CaptureRequest {
    pub out: PathBuf,
    pub scene: String,
    pub dark: bool,
}

impl CaptureRequest {
    pub fn from_env() -> Option<Self> {
        let out = PathBuf::from(std::env::var("FINI_CAPTURE").ok()?);
        let scene = std::env::var("FINI_SCENE").unwrap_or_else(|_| "inbox".into());
        let dark = std::env::var("FINI_APPEARANCE").is_ok_and(|a| a == "dark");
        Some(CaptureRequest { out, scene, dark })
    }

    pub fn theme(&self) -> ThemeMode {
        if self.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    }
}

/// The design's clock: 9:41 on Friday 11 December 2026, AEDT (UTC+11).
pub const NOW: i64 = 1_796_942_460_000;
pub const TZ: i32 = 660;

/// Minutes before 9:41, in Unix ms.
fn t(mins_before_941: i64) -> i64 {
    NOW - mins_before_941 * 60_000
}

/// The mailbox the design frames show (window-unified-inbox-*.png).
pub fn mailbox(scene: &str) -> Mailbox {
    use MailClass::*;
    let b = Builder::default()
        .account("personal", "Personal", "patrick@personal.example")
        .account("deverge", "Deverge", "patrick@deverge.example")
        .account("client", "Client", "patrick@client.example")
        .thread("deverge", "t-harbour", "Harbour Legal", "Signed: Services Agreement v3 — countersign by Fri", Critical, &[fini_core::label::Label::Starred, fini_core::label::Label::Important])
        .snippet("t-harbour", "Both parties have signed except Deverge. Please countersign by Friday 5pm AEDT.")
        .from_addr("t-harbour", "contracts@harbourlegal.example")
        .at("t-harbour", t(0))
        .thread("personal", "t-google", "Google", "New sign-in on Windows", Critical, &[])
        .snippet("t-google", "A new sign-in on Windows was detected for your account.")
        .at("t-google", t(3))
        .thread("client", "t-sam", "Sam Okafor", "Re: Sprint 12 scope — one change on payments", Important, &[])
        .snippet("t-sam", "Thanks for the breakdown. Can we move the refund flow into the next sprint?")
        .at("t-sam", t(29))
        .thread("personal", "t-mia", "Mia Chen", "Dinner Saturday?", Important, &[])
        .snippet("t-mia", "We could do the new place on Brunswick St, 7pm works for us.")
        .at("t-mia", t(46))
        .thread("deverge", "t-xero", "Xero", "BAS for Oct–Dec is ready to lodge", Important, &[])
        .snippet("t-xero", "Your activity statement has been prepared and is ready for review.")
        .at("t-xero", t(81))
        .thread("client", "t-github", "GitHub", "[tc-portal] Review requested on #9512", Important, &[])
        .snippet("t-github", "Patrick, you have been requested to review: Refactor billing adjustments.")
        .at("t-github", t(60 * 24))
        .thread("deverge", "t-aws", "AWS Billing", "Your invoice for November is available", Important, &[])
        .snippet("t-aws", "Total due: USD 412.88. View the invoice in the Billing and Cost Management console.")
        .at("t-aws", t(60 * 24 + 30))
        .thread("deverge", "t-linear", "Linear", "Weekly digest", Notification, &[])
        .thread("personal", "t-shop", "Shop", "Winter sale", Marketing, &[])
        // The frame draws only Harbour Legal as unread.
        .without("t-sam", &[fini_core::label::Label::Unread])
        .without("t-mia", &[fini_core::label::Label::Unread])
        .without("t-xero", &[fini_core::label::Label::Unread])
        .without("t-github", &[fini_core::label::Label::Unread])
        .without("t-aws", &[fini_core::label::Label::Unread])
        .attachments("t-harbour", 1)
        // The Screener frame's three new senders and a blocked one.
        .thread("deverge", "t-olivia", "Olivia Park", "Intro: design partnership for Q1?", Important, &[fini_core::label::Label::Screener])
        .snippet("t-olivia", "Hi Patrick — I run a small product studio in Melbourne and saw your work on Allele.")
        .from_addr("t-olivia", "olivia@northwind.example")
        .at("t-olivia", t(-21))
        .thread("personal", "t-deals", "deals@shopmail.example", "48 hours only: 40% off everything", Marketing, &[fini_core::label::Label::Screener])
        .snippet("t-deals", "List-Unsubscribe present · bulk sender")
        .from_addr("t-deals", "deals@shopmail.example")
        .at("t-deals", t(26))
        .thread("client", "t-status", "noreply@status.example", "Scheduled maintenance 14 Dec", Notification, &[fini_core::label::Label::Screener])
        .snippet("t-status", "Planned maintenance window, 14 Dec 02:00–04:00 UTC.")
        .from_addr("t-status", "noreply@status.example")
        .at("t-status", t(61))
        .thread("personal", "t-spam1", "promo@offers.example", "You have won", Marketing, &[fini_core::label::Label::ScreenedOut])
        .without("t-spam1", &[fini_core::label::Label::Inbox]);
    let mut mb = lane_extras(b, scene).build();
    lane_tags(&mut mb, scene);
    // The frame's footer and Agents card: every account synced, one agent
    // connected over MCP with three actions to review.
    for a in &mut mb.accounts {
        a.last_sync = Some("09:40".into());
    }
    mb.mcp_enabled = true;
    // The Screener frame's Allowed tab: senders let through so far.
    mb.screener_allowed.insert(fini_core::ids::AccountId::new("deverge"), 212);
    mb.agents = vec![crate::state::mailbox::AgentPresence {
        name: "Bob via MCP".into(),
        live: true,
        summary: "Marked 12 newsletters done, starred 1 contract, drafted 2 replies for review.".into(),
        to_review: 3,
    }];
    mb
}

/// The lane frames' extra threads: the Critical lane's four
/// (window-critical-lane) and the Notifications lane's six
/// (window-notifications-lane). Other scenes keep the inbox frame's mail.
fn lane_extras(b: Builder, scene: &str) -> Builder {
    use fini_core::label::Label::Important as Imp;
    use MailClass::*;
    match scene {
        "critical" => b
            .snippet("t-harbour", "Deadline Fri 5:00 pm AEDT · DocuSign")
            .thread("deverge", "t-ato", "ATO", "Your BAS for Oct–Dec is due 28 Feb", Critical, &[])
            .snippet("t-ato", "Amount payable $4,812.00 · lodge via Xero")
            .at("t-ato", t(81))
            .snippet("t-google", "If this wasn't you, secure your account now")
            .at("t-google", t(159))
            .thread("client", "t-sam-cr", "Sam Okafor", "Change request: refund flow into Sprint 12", Critical, &[])
            .snippet("t-sam-cr", "Needs your yes/no before Thursday standup")
            .at("t-sam-cr", t(60 * 24)),
        "notifications" => b
            .thread("client", "t-gh-review", "GitHub", "Review requested: tc-portal #9512", Notification, &[Imp])
            .snippet("t-gh-review", "You were requested by a teammate · 3 files")
            .at("t-gh-review", t(11))
            .thread("deverge", "t-vercel", "Vercel", "Deploy failed: pn-website production", Notification, &[Imp])
            .snippet("t-vercel", "Build error in app/layout.tsx")
            .at("t-vercel", t(39))
            .thread("deverge", "t-aws-inv", "AWS Billing", "November invoice available — USD 412.88", Notification, &[Imp])
            .snippet("t-aws-inv", "")
            .at("t-aws-inv", t(90))
            .thread("client", "t-gh-ci", "GitHub", "[tc-portal] CI passed on dev", Notification, &[Imp])
            .snippet("t-gh-ci", "")
            .at("t-gh-ci", t(103))
            .thread("personal", "t-linear-d", "Linear", "3 issues assigned to you this week", Notification, &[Imp])
            .snippet("t-linear-d", "")
            .at("t-linear-d", t(121))
            .thread("deverge", "t-sentry", "Sentry", "New issue: TypeError in checkout.ts", Notification, &[Imp])
            .snippet("t-sentry", "12 events · 4 users")
            .at("t-sentry", t(166)),
        // The thread-reading frame: three earlier messages above the newest.
        "reading" | "reply" => b
            .earlier("t-harbour", 1, "Jordan — Harbour Legal", "jordan@harbourlegal.example", "Attaching v2 with the liability changes you asked for...", t(5491))
            .earlier("t-harbour", 2, "Patrick D'Orival", "patrick@deverge.example", "Thanks — happy with 9.2 if the cap is fees paid in the prior 12 months.", t(5349))
            .earlier("t-harbour", 3, "Jordan — Harbour Legal", "jordan@harbourlegal.example", "Agreed. Sending v3 through DocuSign shortly.", t(4356)),
        // The search frame's last result: a starred booking from Monday.
        "search" => b
            .thread("personal", "t-qantas", "Qantas", "Your booking is confirmed — SYD to MEL", Important, &[fini_core::label::Label::Starred])
            .snippet("t-qantas", "Booking reference QF7K2P. Check in opens 24 hours before departure.")
            .without("t-qantas", &[fini_core::label::Label::Unread])
            .at("t-qantas", t(4 * 60 * 24)),
        _ => b,
    }
}

/// The lane frames' reason chips and the Critical lane's tab counts.
fn lane_tags(mb: &mut Mailbox, scene: &str) {
    let tags: &[(&str, &str)] = match scene {
        "critical" => &[("t-harbour", "Contract"), ("t-ato", "Money due"), ("t-google", "Security"), ("t-sam-cr", "Decision")],
        "notifications" => &[("t-vercel", "Failed"), ("t-aws-inv", "Invoice"), ("t-gh-ci", "Muted rule"), ("t-linear-d", "Digest"), ("t-sentry", "Alert")],
        _ => &[],
    };
    for (id, tag) in tags {
        mb.tags.insert(fini_core::ids::ThreadId::new(*id), tag.to_string());
    }
    if scene == "reading" {
        mb.summaries.insert(
            fini_core::ids::ThreadId::new("t-harbour"),
            crate::state::mailbox::ThreadSummary {
                by: "local model (llama3.1:8b)".into(),
                text: "4 messages. Contract v3 is signed by the other party; you must countersign by Fri 5pm AEDT. Only change: clause 9.2 liability cap.".into(),
            },
        );
        mb.touch();
    }
    // Every frame that shows Harbour Legal names Bob as the one who starred it.
    mb.starred_by.insert(fini_core::ids::ThreadId::new("t-harbour"), "Bob".into());
    if scene == "critical" {
        if let Some(th) = mb.threads.iter_mut().find(|t| t.id.as_str() == "t-google") {
            th.subject = "Security alert: new sign-in on Windows".into();
        }
        mb.critical_waiting = 2;
        mb.critical_done_today = 9;
        mb.touch();
    }
}

/// Harbour Legal's message as the frame's reader shows it: the body, the
/// signed PDF (412 KB) and the headers the metadata panel parses.
pub fn harbour_raw() -> Vec<u8> {
    // Headers and body up to the PDF part, kept as a raw message (and out of
    // the .rs sources, which may not name the boundary host, REQ-PRV-38).
    let head: &[u8] = include_bytes!("../fixtures/harbour-legal.eml");
    let mut raw = head.to_vec();
    // 412 KB of filler lines standing in for the PDF.
    let line = [b'x'; 76];
    while raw.len() - head.len() < 412 * 1024 - 77 {
        raw.extend_from_slice(&line);
        raw.extend_from_slice(b"\r\n");
    }
    raw.extend_from_slice(b"\r\n--b1--\r\n");
    raw
}

/// The `html-mail` scene's body: a synthetic designed newsletter (a centred
/// 600 px table on a tinted page, taller than the window, with buttons and a
/// remote logo), for capturing how the reader draws HTML mail.
pub fn html_newsletter_raw() -> Vec<u8> {
    include_bytes!("../fixtures/html-newsletter.eml").to_vec()
}

/// Point the reader at the frame's message: its raw source, Gmail's facts
/// and a local re-verification that agrees with the provider.
pub fn configure_reader() {
    use fini_mime::authres::AuthStatus;
    use fini_mime::localauth::{LocalAuthResult, LocalDkim};
    let id = fini_core::ids::MessageId::new("t-harbour-m1");
    let mut src = crate::reader::MemorySource::default();
    src.insert(id.clone(), harbour_raw());
    src.facts.insert(
        id.clone(),
        fini_mime::metadata::ProviderFacts { labels: vec!["INBOX".into(), "IMPORTANT".into(), "STARRED".into()], thread_id: Some("18c4f2a9e1".into()), ..Default::default() },
    );
    src.local.insert(
        id,
        LocalAuthResult { dkim: vec![LocalDkim { domain: "harbourlegal.example".into(), selector: "hl1".into(), status: AuthStatus::Pass }], dmarc: Some(AuthStatus::Pass), dmarc_domain: Some("harbourlegal.example".into()) },
    );
    crate::reader::configure(|s| s.source = Box::new(src));
}

/// Open the metadata panel in every reader, as the frame draws it.
pub fn show_metadata() {
    for s in crate::reader::states() {
        s.borrow_mut().metadata = true;
    }
}

/// The search frame's query (window-search-results).
pub const SEARCH_QUERY: &str = "from:harbourlegal has:attachment after:2026/11/01";

/// Show the search frame's results: the query in the box and seven rows,
/// every account answered by the server.
pub fn search_results(model: &mut WindowModel) {
    use crate::search::source::{Hit, Page};
    let ids = ["t-harbour", "t-sam", "t-mia", "t-xero", "t-github", "t-aws", "t-qantas"];
    let (accounts, hits): (Vec<_>, Vec<Hit>) = {
        let s = model.shared.borrow();
        let mb = &s.mailbox;
        let accounts = mb.accounts.iter().map(|a| (a.account.id.clone(), a.short_label.clone())).collect();
        let hits = ids
            .iter()
            .filter_map(|id| mb.threads.iter().find(|t| t.id.as_str() == *id))
            .map(|t| {
                let m = t.messages.last().and_then(|m| mb.messages.get(m));
                Hit {
                    account: t.account_id.clone(),
                    thread: t.id.clone(),
                    message: m.map(|m| m.id.clone()).unwrap_or_else(|| fini_core::ids::MessageId::new(format!("{}-m1", t.id.as_str()))),
                    date_ms: t.last_date_ms,
                    subject: t.subject.clone(),
                    from: m.map(|m| m.from.name.clone().unwrap_or_default()).unwrap_or_default(),
                    snippet: m.map(|m| m.snippet.clone()).unwrap_or_default(),
                }
            })
            .collect();
        (accounts, hits)
    };
    let mut merge = crate::search::merge::Merge::new(accounts.iter().map(|(a, _): &(fini_core::ids::AccountId, String)| a.clone()));
    for (a, _) in &accounts {
        let page = hits.iter().filter(|h| &h.account == a).cloned().collect();
        merge.page(a, Page { hits: page, next: None });
    }
    // The frame's footer: the local index answered too, in 84 ms overall.
    merge.local = hits.iter().filter(|h| h.thread.as_str() == "t-harbour").cloned().collect();
    model.search.text = SEARCH_QUERY.into();
    model.go(crate::state::mailbox::View::Search(SEARCH_QUERY.into()));
    crate::search::area(model, |a, w| {
        for (id, name) in &accounts {
            a.account_names.insert(id.to_string(), name.clone());
        }
        crate::search::deliver_into(a, w, SEARCH_QUERY, &merge);
        a.timings.insert(SEARCH_QUERY.into(), 84);
    });
    model.cursor = 0;
}

/// The compose-new-message frames: a new message from Deverge to Jordan
/// and Sam, with body, signature and one attachment. Returns the compose
/// window's model, sized as the frame.
pub fn compose_window(shared: &SharedRef) -> WindowModel {
    let mut viewer = WindowModel::new(shared.clone(), WindowKind::Viewer);
    viewer.view = crate::state::mailbox::View::Important;
    viewer.cursor = viewer.rows().iter().position(|r| r.thread.as_str() == "t-harbour").unwrap_or(0);
    viewer.run("fini.compose");
    let eng = crate::compose::engine(shared);
    let draft = {
        let mut e = eng.borrow_mut();
        let id = *e.hosts.values().next().expect("a composer");
        let c = e.get_mut(id).expect("composer");
        c.account = fini_core::ids::AccountId::new("deverge");
        c.from = "patrick@deverge.example".into();
        c.saved_at_ms = Some(NOW + 11 * 60_000);
        c.from_name = Some("Patrick D'Orival".into());
        c.to = "Jordan Lee <jordan@harbourlegal.example>, Sam Okafor <sam@deverge.example>".into();
        c.subject = "Re: Services Agreement v3".into();
        c.body = "Hi Jordan,\n\nCountersigned — you should have the completed envelope now. Thanks for turning 9.2 around quickly.\n\n**Next:** can you send the executed PDF to accounts@ for our records?".into();
        c.signature_html = Some("Patrick D'Orival<br>Director, Deverge Consulting".into());
        c.attachments.push(crate::compose::original::Attachment { name: "Services_Agreement_v3_countersigned.pdf".into(), mime: "application/pdf".into(), bytes: vec![0; 418 * 1024], inline_cid: None });
        c.field = crate::compose::composer::Field::To;
        let d = crate::compose::host_draft(c);
        e.hosts.clear();
        e.hosts.insert(d.id, id);
        d
    };
    let mut m = WindowModel::compose_window(shared.clone(), draft);
    m.frame = Some(Frame { x: 80.0, y: 60.0, w: 821.0, h: 721.0 });
    m
}

/// The compose-reply-inline frame: a reply open at the foot of the thread
/// with the frame's sentence typed, the body focused.
pub fn open_reply(model: &mut WindowModel) {
    model.run("fini.reply");
    const BODY: &str = "Thanks Jordan — countersigned just now. Please send the executed copy to accounts@.";
    let eng = crate::compose::engine(&model.shared);
    if let Some(host) = model.compose.as_mut() {
        host.draft.body = crate::state::text::TextBuffer::new(BODY);
        host.draft.focus = crate::state::compose::ComposeFocus::Body;
        let mut e = eng.borrow_mut();
        if let Some(id) = e.hosts.get(&host.draft.id).copied() {
            if let Some(c) = e.get_mut(id) {
                c.body = BODY.into();
            }
        }
    }
}

/// The settings-signatures-and-compose frame's settings: the Compose pane
/// remembered, two aliases on their Gmail signatures.
pub fn settings_compose(s: &mut crate::settings::Settings) {
    settings_pane(s, "compose");
}

/// The settings frames: the two aliases on their Gmail signatures, and the
/// pane `id` remembered so Settings opens on it.
pub fn settings_pane(s: &mut crate::settings::Settings, id: &str) {
    use crate::settings::model::SignatureRow;
    s.compose.signatures = ["patrick@deverge.example", "accounts@deverge.example"]
        .iter()
        .map(|a| SignatureRow { address: (*a).into(), source: "gmail".into(), ..Default::default() })
        .collect();
    // The frames' three accounts, Deverge first and selected.
    use crate::settings::model::AccountSettings;
    if s.accounts.is_empty() {
        let acc = |id: &str, address: &str, name: &str, label: &str, color: u8, ownership: &str| AccountSettings {
            id: id.into(),
            kind: "gmail".into(),
            address: address.into(),
            name: name.into(),
            label: label.into(),
            color,
            ownership: ownership.into(),
            unified: true,
            sync_enabled: true,
            ..Default::default()
        };
        s.accounts = vec![
            acc("deverge", "patrick@deverge.example", "Deverge", "DEV", 3, "mine"),
            acc("personal", "patrick@personal.example", "Personal", "PER", 5, "mine"),
            acc("client", "patrick@client.example", "Client", "CLI", 1, "client"),
        ];
    }
    let ui = s.extra.entry("ui").or_insert_with(|| serde_json::Value::Object(Default::default()));
    if let Some(o) = ui.as_object_mut() {
        o.insert("settings_pane".into(), serde_json::Value::from(id));
    }
}

/// The add-account sheet in the state an onboarding frame draws (D151):
/// `picker` or `waiting` (the browser sign-in under way).
pub fn add_account(v: &mut crate::views::settings::SettingsView, state: &str) {
    let mut a = crate::accounts::AddAccount::new();
    if state == "waiting" {
        a.step = crate::accounts::Step::Waiting { account: fini_core::ids::AccountId::new("new") };
    }
    v.adding = Some(a);
}

/// Context Menus — Message Row (D150): the menu open on the second row of
/// the Important list, Done highlighted as the frame draws it.
pub fn row_menu(model: &mut WindowModel) {
    model.open_row_menu(1, (430.0, 250.0));
    if let Some(m) = model.row_menu.as_mut() {
        m.highlight = m.items.iter().position(|i| i.as_ref().is_some_and(|i| i.title == "Done"));
    }
}

/// window-empty-loading-offline-states (D149): Important emptied (Critical
/// too, so no band), then the state the panel shows: `clear`, `loading`
/// (Deverge's first sync), `offline` (six changes queued) or `auth`
/// (Client's sign-in expired, filtered to Client).
pub fn empty_list(model: &mut WindowModel, state: &str) {
    use crate::state::mailbox::{Health, View};
    let gone: std::collections::BTreeSet<_> = model.rows().into_iter().map(|r| r.thread).collect();
    let mut s = model.shared.borrow_mut();
    s.mailbox.threads.retain(|t| !gone.contains(&t.id));
    s.mailbox.touch();
    let id_of = |s: &crate::views::main::model::Shared, short: &str| s.mailbox.accounts.iter().find(|a| a.short_label == short || a.account.display_name == short).map(|a| a.id().clone());
    match state {
        "loading" => {
            if let Some(a) = s.mailbox.accounts.iter_mut().find(|a| a.account.display_name == "Deverge") {
                a.health = Health::FirstSync { done: 1204, total: 3880 };
            }
        }
        "offline" => {
            s.mailbox.online = false;
            if let Some(a) = id_of(&s, "Deverge") {
                for i in 0..6 {
                    let d = fini_core::triage::LabelDelta { message: fini_core::ids::MessageId::new(format!("queued-{i}")), add: Default::default(), remove: Default::default() };
                    s.mailbox.queue.push((a.clone(), d));
                }
            }
        }
        "auth" => {
            if let Some(a) = s.mailbox.accounts.iter_mut().find(|a| a.account.display_name == "Client") {
                a.health = Health::AuthExpired;
            }
            if let Some(a) = id_of(&s, "Client") {
                drop(s);
                model.filter = vec![a];
                model.view = View::Important;
                return;
            }
        }
        _ => {}
    }
    drop(s);
    model.view = View::Important;
}

/// Sync Activity (REQ-WIN-24): Deverge up to date, Client rate limited with a refused
/// label set aside, Personal in its first full sync, and the feed those cycles logged.
pub fn sync_activity(cx: &mut App) {
    use fini_core::ids::AccountId;
    use fini_platform::log::{ActivityLine, ActivityRing};
    use fini_sync::{AccountStatus, SyncState};
    use tracing::Level;
    let at = |secs_before: i64| (NOW - secs_before * 1000) as u64;
    let statuses = vec![
        (AccountId::new("deverge"), AccountStatus { state: SyncState::Ok, last_ok_ms: Some(at(12)), next_due_ms: Some(at(-48)), ..Default::default() }),
        (AccountId::new("client"), AccountStatus { state: SyncState::Syncing, catching_up: true, pending: 3, set_aside: 2, last_ok_ms: Some(at(340)), next_due_ms: Some(at(-25)), ..Default::default() }),
        (AccountId::new("personal"), AccountStatus { state: SyncState::FullResync { pages_done: 7, messages_fetched: 3_480 }, last_ok_ms: None, next_due_ms: Some(at(-1)), ..Default::default() }),
    ];
    let ring = ActivityRing::new(fini_platform::log::ACTIVITY_LINES);
    let lines: &[(i64, Level, &str, &str)] = &[
        (95, Level::INFO, "fini_sync::engine", "sync: cycle account=deverge state=ok ms=742 pending=0 set_aside=0 next_in_s=60"),
        (88, Level::INFO, "fini_app::integration", "inbox: loading messages=3480 first_load=true"),
        (79, Level::WARN, "fini_sync::engine", "sync: label refused, changes needing it set aside account=client label=fini/class/critical status=400 Invalid request"),
        (79, Level::WARN, "fini_sync::engine", "sync: outbox flushed with refusals account=client set_aside=2 of=5 labels=[\"fini/class/critical\"]"),
        (61, Level::INFO, "fini_sync::engine", "sync: cycle account=personal state=full_resync ms=2310 pending=0 set_aside=0 full_sync_fetched=3480 next_in_s=1"),
        (47, Level::INFO, "fini_app::integration", "inbox: loaded messages=3480 ms=1904 in_model=3480"),
        (35, Level::WARN, "fini_sync::engine", "sync: cycle failed account=client error=RateLimited { retry_after_ms: Some(60000) }"),
        (12, Level::INFO, "fini_sync::engine", "sync: cycle account=deverge state=ok ms=655 pending=0 set_aside=0 next_in_s=60"),
        (2, Level::INFO, "fini_sync::engine", "sync: cycle account=personal state=full_resync ms=1988 pending=0 set_aside=0 full_sync_fetched=3480 next_in_s=1"),
    ];
    for (b, level, target, text) in lines {
        ring.push(ActivityLine { at_ms: NOW - b * 1000, level: *level, target: (*target).into(), text: (*text).into() });
    }
    crate::views::activity::set_sources(cx, std::rc::Rc::new(move |_| statuses.clone()), ring);
}

/// Open the scene's window and capture it once it has painted, then quit.
pub fn run(cx: &mut App, shared: SharedRef, req: CaptureRequest) {
    if let Some(state) = req.scene.strip_prefix("add-") {
        // onboarding frames (D151): Settings › Accounts with the add sheet open.
        settings_pane(&mut shared.borrow_mut().settings, "accounts");
        crate::views::settings::open(cx);
        // The window opens on a later turn of the loop: open the sheet then.
        let state = state.to_string();
        cx.spawn(async move |cx| {
            for _ in 0..40 {
                cx.background_executor().timer(Duration::from_millis(25)).await;
                let done = cx
                    .update(|cx| match crate::views::settings::window(cx) {
                        Some(w) => w
                            .update(cx, |v, _, cx| {
                                add_account(v, &state);
                                cx.notify();
                            })
                            .is_ok(),
                        None => false,
                    });
                if done {
                    break;
                }
            }
        })
        .detach();
        cx.activate(true);
        return capture_after(cx, req, false);
    }
    if req.scene == "settings" || req.scene.starts_with("settings-") {
        let id = req.scene.strip_prefix("settings-").unwrap_or("compose").to_string();
        settings_pane(&mut shared.borrow_mut().settings, &id);
        crate::views::settings::open(cx);
        cx.activate(true);
        return capture_after(cx, req, false);
    }
    if req.scene == "sync-activity" {
        sync_activity(cx);
        crate::views::activity::open(cx, None);
        cx.activate(true);
        return capture_after(cx, req, false);
    }
    if req.scene == "compose" {
        let model = compose_window(&shared);
        crate::app::open_main(cx, model).detach();
        cx.activate(true);
        return capture_after(cx, req, false);
    }
    let mut model = WindowModel::new(shared, WindowKind::Viewer);
    model.frame = Some(Frame { x: 80.0, y: 60.0, w: 1440.0, h: 944.0 });
    // The inbox frames show the Important tab; the Screener frame its list.
    model.view = match req.scene.as_str() {
        "screener" => crate::state::mailbox::View::Screener,
        "critical" => crate::state::mailbox::View::Critical,
        "notifications" => crate::state::mailbox::View::Notifications,
        "raw" => crate::state::mailbox::View::Inbox,
        _ => crate::state::mailbox::View::Important,
    };
    if matches!(req.scene.as_str(), "reading" | "reply" | "html-reading") {
        // Reader Off (stacked) with Harbour Legal open full width.
        model.layout.reader = crate::state::layout::ReaderPosition::Off;
        model.cursor = model.rows().iter().position(|r| r.thread.as_str() == "t-harbour").unwrap_or(0);
        model.stacked_open = true;
        model.focus = crate::views::main::model::Pane::Reader;
    }
    if req.scene == "search" {
        search_results(&mut model);
    }
    if req.scene == "menu" {
        row_menu(&mut model);
    }
    if let Some(state) = req.scene.strip_prefix("empty-") {
        empty_list(&mut model, state);
    }
    if req.scene == "reply" {
        open_reply(&mut model);
    }
    // The palette and shortcut frames: open over the Important list, the
    // palette with a query typed in (Snooze is unshipped in M1, so not the frame's "snooze").
    if req.scene == "palette" {
        model.run("fini.palette");
        model.palette_type("go to");
    }
    if req.scene == "shortcuts" {
        model.run("fini.shortcuts");
    }
    if matches!(req.scene.as_str(), "screener" | "notifications") {
        // The cursor on the first new sender, below the Critical band's rows.
        model.cursor = model.rows().iter().position(|r| !r.critical_band).unwrap_or(0);
    }
    configure_reader();
    // The html-mail scenes: an HTML body in the inbox frame's reader
    // (html-mail) or open full width (html-reading), with no metadata panel
    // over it.
    let html = matches!(req.scene.as_str(), "html-mail" | "html-reading");
    if html {
        let mut src = crate::reader::MemorySource::default();
        src.insert(fini_core::ids::MessageId::new("t-harbour-m1"), html_newsletter_raw());
        crate::reader::configure(|s| s.source = Box::new(src));
    }
    // Open with the panel showing: a late toggle may never be drawn. The
    // raw source frame shows the raw view instead (opened once painted).
    let raw = req.scene == "raw";
    crate::reader::configure(|s| if raw { s.raw_on_open = true } else if !html { s.metadata_on_open = true });
    crate::app::open_main(cx, model).detach();
    cx.activate(true);
    capture_after(cx, req, !raw && !html);
}

/// Wait for the window to paint, capture it, then quit.
fn capture_after(cx: &mut App, req: CaptureRequest, metadata: bool) {
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_millis(1000)).await;
        let _ = cx.update(|cx| {
            if metadata {
                show_metadata();
            }
            cx.refresh_windows();
        });
        cx.background_executor().timer(Duration::from_millis(1500)).await;
        let _ = cx.update(|cx| {
            let n = fini_platform::capture::own_window_numbers();
            let r = match n.first() {
                Some(&w) => fini_platform::capture::capture_window(w, &req.out).map_err(|e| e.to_string()),
                None => Err("no window to capture".into()),
            };
            match r {
                Ok(()) => eprintln!("fini: captured {} ({}) to {}", req.scene, if req.dark { "dark" } else { "light" }, req.out.display()),
                Err(e) => eprintln!("fini: capture failed: {e}"),
            }
            cx.quit();
        });
    })
    .detach();
}
