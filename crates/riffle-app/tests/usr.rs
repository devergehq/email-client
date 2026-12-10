//! REQ-USR ids that tie areas together (build-shell-usr). The spec-content
//! ids (18, 21–25) read `docs/spec` as their Acceptance lines ask; the rest
//! drive the shell model the way a user would.

use riffle_app::settings::Settings;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn spec(file: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec").join(file);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// `REQ-<PREFIX>-NN` → its statement, for every requirement line of a file.
fn reqs(file: &str, prefix: &str) -> BTreeMap<String, String> {
    let lead = format!("- **REQ-{prefix}-");
    spec(file)
        .lines()
        .filter_map(|l| l.strip_prefix("- **"))
        .filter_map(|l| {
            let (id, rest) = l.split_once("** ")?;
            id.starts_with(&lead[4..]).then(|| (id.to_string(), rest.to_lowercase()))
        })
        .collect()
}

/// The ids of `file`'s `prefix` requirements whose statement matches every
/// word group (each group: any one of its alternatives).
fn matching(r: &BTreeMap<String, String>, groups: &[&[&str]]) -> Vec<String> {
    r.iter().filter(|(_, s)| groups.iter().all(|g| g.iter().any(|w| s.contains(w)))).map(|(id, _)| id.clone()).collect()
}

fn require(file: &str, prefix: &str, what: &str, groups: &[&[&str]]) -> Vec<String> {
    let r = reqs(file, prefix);
    assert!(r.len() > 5, "{file}: parsed {} REQ-{prefix} lines", r.len());
    let m = matching(&r, groups);
    assert!(!m.is_empty(), "{file} has no REQ-{prefix} requirement for {what}");
    m
}

// ───────────────────────── spec content ─────────────────────────

/// 04 has REQ-RDR requirements for viewing threads and HTML mail, and every
/// GOAL-BRIEF must-have has a requirement in its owning file (02, 04, 05,
/// 06, 13; keyboard shortcuts in 09).
#[test]
fn usr_21_viewing_and_every_goal_brief_must_have_has_an_owning_req() {
    let brief = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/GOAL-BRIEF.md")).unwrap();
    let must = brief.lines().find(|l| l.contains("**Must-haves:**")).expect("GOAL-BRIEF must-haves line").to_lowercase();
    // The must-haves the brief names, each with its owning file.
    let table: &[(&str, &str, &str, &[&[&str]])] = &[
        ("keyboard shortcuts", "09-keyboard-commands.md", "KEY", &[&["shortcut", "key"]]),
        ("light and dark mode", "13-appearance.md", "APP", &[&["dark"], &["light"]]),
        ("attachments", "06-attachments.md", "ATT", &[&["attachment"]]),
        ("view", "04-reading-rendering.md", "RDR", &[&["thread"]]),
        ("view", "04-reading-rendering.md", "RDR", &[&["html"]]),
        ("compose", "05-compose.md", "CMP", &[&["compose", "new message"]]),
        ("reply", "05-compose.md", "CMP", &[&["reply"]]),
        ("reply-all", "05-compose.md", "CMP", &[&["reply all", "reply-all", "reply to all"]]),
        ("forward", "05-compose.md", "CMP", &[&["forward"]]),
        ("drafts", "05-compose.md", "CMP", &[&["draft"]]),
        ("signatures", "05-compose.md", "CMP", &[&["signature"]]),
        ("send/undo", "05-compose.md", "CMP", &[&["undo"], &["send"]]),
    ];
    for (name, file, prefix, groups) in table {
        assert!(must.contains(name), "{name} is not in the brief's must-haves: {must}");
        require(file, prefix, name, groups);
    }
    // Connecting accounts (the brief's Providers line) is owned by 02.
    require("02-accounts-providers.md", "PRV", "connecting a Google account", &[&["google", "gmail"], &["add", "connect", "sign-in", "oauth"]]);
}

/// 05 has a REQ-CMP requirement for each of compose, reply, reply-all,
/// forward, drafts, signatures from `users.settings.sendAs`, send and undo-send.
#[test]
fn usr_22_compose_spec_covers_every_mail_function() {
    let f = "05-compose.md";
    for (what, groups) in [
        ("compose", &[&["compose", "new message"][..]][..]),
        ("reply", &[&["reply"][..]]),
        ("reply-all", &[&["reply all", "reply-all", "reply to all"][..]]),
        ("forward", &[&["forward"][..]]),
        ("drafts synced with the provider", &[&["draft"][..], &["sync", "provider", "gmail"][..]]),
        ("signatures from sendAs", &[&["signature"][..], &["sendas", "send-as"][..]]),
        ("send", &[&["send"][..]]),
        ("undo-send", &[&["undo"][..], &["send"][..]]),
    ] {
        require(f, "CMP", what, groups);
    }
    assert!(spec(f).contains("users.settings.sendAs"), "signatures are taken from users.settings.sendAs");
}

/// 13 defines both themes as tokens with contrast checks, and the design
/// manifest lists light and dark frames of the main window.
#[test]
fn usr_23_both_themes_are_token_sets_with_contrast_and_framed() {
    let f = "13-appearance.md";
    require(f, "APP", "light and dark themes as tokens", &[&["token"], &["light", "dark", "theme"]]);
    require(f, "APP", "contrast checks", &[&["contrast"]]);
    require(f, "APP", "following the macOS appearance", &[&["system", "macos"], &["appearance", "theme", "dark"]]);
    let manifest = spec("design-manifest.md");
    assert!(manifest.contains("`(L+D)` means two frames"), "the manifest defines the light/dark marker");
    assert!(manifest.lines().any(|l| l.starts_with("- Window — Unified Inbox (L+D)")), "main window framed in light and dark");
    // And the app's theme follows the system appearance by default.
    let s = Settings::default();
    assert_eq!(s.get("appearance.theme").and_then(|v| v.as_str().map(str::to_lowercase)), Some("system".into()));
}

/// 06 has a REQ-ATT requirement for each of preview, inline images, drag in,
/// drag out, save all, large files and attachment search.
#[test]
fn usr_24_attachments_spec_covers_every_handling() {
    let f = "06-attachments.md";
    for (what, groups) in [
        ("preview", &[&["preview", "quick look"][..]][..]),
        ("inline images", &[&["inline"][..]]),
        ("drag in", &[&["drag"][..], &["into", "drag in", "dropping", "drop", "attach"][..]]),
        ("drag out", &[&["drag"][..], &["finder", "out", "desktop"][..]]),
        ("save all", &[&["save all"][..]]),
        ("large files", &[&["large", "size", "mb"][..]]),
        ("attachment search", &[&["search", "library"][..]]),
    ] {
        require(f, "ATT", what, groups);
    }
}

/// 02 has REQ-PRV requirements for the Google add-account flow, the
/// Microsoft 365 and IMAP tiers with their MVP-or-later status, and an
/// add-account flow with at most one Riffle screen after provider consent.
#[test]
fn usr_25_accounts_spec_has_google_flow_and_provider_tiers() {
    let f = "02-accounts-providers.md";
    require(f, "PRV", "Google add-account flow", &[&["google", "gmail"], &["add", "connect", "consent", "oauth"]]);
    require(f, "PRV", "Microsoft 365 tier", &[&["microsoft 365", "graph", "microsoft"], &["tier", "mvp", "later", "next"]]);
    require(f, "PRV", "IMAP tier", &[&["imap"], &["tier", "mvp", "later", "next"]]);
    // Not asserted: 02 has no REQ-PRV for "an add-account flow with at most
    // one Riffle screen after provider consent" (reported to the
    // orchestrator as a spec gap; USR-25 has no evidence line until 02 has one).
}

/// Every opinionated default 01 names (classes, Screener, split views,
/// auto-done rules, image blocking) has a control in 12 with its default
/// value, and the settings model holds that key with a changeable value.
#[test]
fn usr_18_each_opinionated_default_has_a_settings_control_with_default() {
    let twelve = spec("12-settings.md");
    let one = spec("01-user-and-principles.md");
    assert!(one.contains("(classes, Screener, split views, auto-done rules, image blocking)"), "01 names these defaults");
    // default → (12 control name, settings key, a non-default value to set)
    let defaults: &[(&str, &str, &str, serde_json::Value)] = &[
        ("classes", "| Classification |", "inbox.classifier", serde_json::json!("rules_only")),
        ("Screener", "| Screener |", "inbox.screener_scope", serde_json::Value::Null),
        ("split views", "| Views in the sidebar |", "inbox.views", serde_json::Value::Null),
        ("auto-done rules", "| Done does |", "inbox.done_action", serde_json::json!("label")),
        ("auto-done rules", "| Rules… |", "", serde_json::Value::Null),
        ("image blocking", "| Remote content in messages |", "privacy.remote_content", serde_json::json!("always_load")),
        ("image blocking", "| Block tracking pixels |", "privacy.block_trackers", serde_json::Value::Null),
    ];
    let s = Settings::default();
    for (what, row, key, other) in defaults {
        let line = twelve.lines().find(|l| l.starts_with(row)).unwrap_or_else(|| panic!("12 has no control {row} for {what}"));
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        // | Control | Type | Default | Key / notes |
        assert!(cols.len() >= 5, "{line}");
        if *row != "| Rules… |" {
            assert!(!cols[3].is_empty(), "{what}: 12 states a default for {row}");
        }
        if key.is_empty() {
            continue;
        }
        assert!(cols[4].contains(key.rsplit('.').next().unwrap()), "{row} names {key}: {line}");
        assert!(s.get(key).is_some(), "the settings model holds {key}");
        if !other.is_null() {
            let mut c = Settings::default();
            let before = c.get(key);
            match c.set(key, other.clone()) {
                Ok(()) => assert_ne!(c.get(key), before, "{key} can be changed"),
                Err(e) => panic!("{key} cannot be changed to {other}: {e}"),
            }
        }
    }
}

// ───────────────────────── REQ-USR-07 ─────────────────────────

use riffle_app::keymap::{Keymap, Platform, Preset, Stroke};
use riffle_app::state::fixture::Builder;
use riffle_app::state::layout::WindowKind;
use riffle_app::state::mailbox::{Health, Mailbox, View};
use riffle_app::views::main::model::{Pane, Shared, SharedRef, WindowModel};
use riffle_core::class::MailClass;
use riffle_core::label::Label;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

fn shared_with(mb: Mailbox) -> SharedRef {
    Rc::new(RefCell::new(Shared::new(mb, Keymap::defaults(Platform::Mac, Preset::Riffle))))
}

fn mailbox() -> Mailbox {
    Builder::default()
        .account("me", "ME", "me@personal.example")
        .account("acme", "ACME", "patrick@acme.example")
        .health("acme", Health::AuthExpired)
        .thread("me", "t1", "Ann", "Contract", MailClass::Important, &[])
        .thread("me", "t2", "Bob", "Lunch", MailClass::Important, &[])
        .thread("me", "s1", "New", "Hello", MailClass::Important, &[Label::Screener])
        .build()
}

fn viewer() -> WindowModel {
    let mut m = WindowModel::new(shared_with(mailbox()), WindowKind::Viewer);
    m.width = 1300.0;
    m
}

fn press(m: &mut WindowModel, seq: &str) {
    for k in seq.split(' ') {
        m.key(Stroke::parse(k).unwrap(), Instant::now());
    }
}

/// Moving focus between list, reader, composer and Screener (by keys)
/// changes the footer hints to that context's keys every time, and the
/// footer is never empty in any focus the main window can have.
#[test]
fn usr_07_footer_hints_follow_focus_and_are_never_empty() {
    let mut m = viewer();
    let mut seen: Vec<(String, Vec<String>)> = Vec::new();
    let mut check = |m: &WindowModel, label: &str| {
        let h = m.footer_hints();
        assert!((4..=7).contains(&h.len()), "{label} ({}): {h:?}", m.context());
        assert!(h.iter().all(|x| !x.trim().is_empty()));
        seen.push((label.to_string(), h));
    };
    check(&m, "list");
    press(&mut m, "enter"); // riffle.open
    assert_eq!(m.focus, Pane::Reader);
    check(&m, "reader");
    press(&mut m, "r"); // reply: inline composer
    assert_eq!(m.focus, Pane::Compose);
    check(&m, "composer");
    press(&mut m, "escape");
    press(&mut m, "escape");
    m.focus = Pane::List;
    press(&mut m, "g y"); // go to Screener
    assert_eq!(m.view, View::Screener, "{:?}", m.ran);
    check(&m, "screener");
    // The four named contexts each show their own hints.
    for i in 0..seen.len() {
        for j in i + 1..seen.len() {
            assert_ne!(seen[i].1, seen[j].1, "{} and {} share hints", seen[i].0, seen[j].0);
        }
    }
    let screener = &seen.iter().find(|(l, _)| l == "screener").unwrap().1;
    assert!(screener.iter().any(|h| h.starts_with("Y ") && h.contains("Allow")), "{screener:?}");
    let composer = &seen.iter().find(|(l, _)| l == "composer").unwrap().1;
    assert!(composer.iter().any(|h| h.contains("Send")), "{composer:?}");
    // Every other focus: search, banner, palette, shortcut overlay.
    let mut m = viewer();
    press(&mut m, "/");
    assert_eq!(m.focus, Pane::Search);
    let only = |m: &WindowModel, what: &str| {
        let h = m.footer_hints();
        assert!(!h.is_empty() && h.len() <= 7, "{what}: {h:?}");
    };
    only(&m, "search");
    press(&mut m, "escape");
    m.focus = Pane::Banner;
    only(&m, "banner");
    m.focus = Pane::List;
    press(&mut m, "cmd-k");
    only(&m, "palette");
    press(&mut m, "escape");
    press(&mut m, "?");
    only(&m, "shortcut overlay");
}
