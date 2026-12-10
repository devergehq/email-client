//! Keymap, palette and user keymap file (09, KEY).

use riffle_app::commands;
use riffle_app::keymap::chord::{ChordState, KeyOutcome};
use riffle_app::keymap::user::{self, KeymapFile};
use riffle_app::keymap::{recording_warnings, KeySeq, Keymap, Platform, Preset, Resolution, Stroke};
use riffle_app::palette::{self, Entry, Usage};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn script(args: &[&str]) -> String {
    let out = Command::new("python3")
        .current_dir(root())
        .arg("scripts/keymap-check.py")
        .arg("docs/spec/09-keyboard-commands.md")
        .args(args)
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "keymap-check failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

fn res(km: &Keymap, ctx: &str, keys: &str) -> Option<String> {
    match km.resolve(ctx, &KeySeq::parse(keys).unwrap().0) {
        Resolution::Command { command, .. } => Some(command),
        _ => None,
    }
}

type Fixture = BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>>;

#[test]
fn key_02_default_keymap_matches_script_fixture() {
    let fx: Fixture = serde_json::from_str(&script(&["--fixture"])).unwrap();
    for (p, name) in [(Platform::Mac, "mac"), (Platform::Windows, "win")] {
        let ours = Keymap::defaults(p, Preset::Riffle).fixture();
        let theirs = &fx[name];
        let mut diffs = Vec::new();
        for (ctx, binds) in theirs {
            for (k, c) in binds {
                if ours.get(ctx).and_then(|b| b.get(k)) != Some(c) {
                    diffs.push(format!("{name} missing {ctx} {k} {c}"));
                }
            }
        }
        for (ctx, binds) in &ours {
            for (k, c) in binds {
                if theirs.get(ctx).and_then(|b| b.get(k)) != Some(c) {
                    diffs.push(format!("{name} extra {ctx} {k} {c}"));
                }
            }
        }
        assert!(diffs.is_empty(), "{diffs:#?}");
    }
}

#[test]
fn key_03_key_04_check_reports_zero_on_both_platforms_and_presets() {
    for p in [Platform::Mac, Platform::Windows] {
        for preset in [Preset::Riffle, Preset::Superhuman] {
            let r = Keymap::defaults(p, preset).check();
            assert!(r.collisions.is_empty(), "{p:?} {preset:?} collisions {:?}", r.collisions);
            assert!(r.undeclared_shadows.is_empty(), "{:?}", r.undeclared_shadows);
            assert!(r.chord_conflicts.is_empty(), "{:?}", r.chord_conflicts);
            assert!(r.text_leaks.is_empty(), "{:?}", r.text_leaks);
            assert!(r.reserved_hits.is_empty(), "{:?}", r.reserved_hits);
            assert!(r.kept_violations.is_empty(), "{:?}", r.kept_violations);
        }
    }
    let out = script(&[]);
    assert!(out.contains("KEYMAP-CHECK collisions=0 undeclared_shadows=0 chord_conflicts=0 text_leaks=0 reserved_hits=0 kept_violations=0 RESULT=PASS"), "{out}");
    // The new contexts are covered by the same check.
    let km = Keymap::defaults(Platform::Mac, Preset::Riffle);
    for ctx in ["Screener", "AgentDrafts", "AgentDraftEdit", "AttachmentLibrary", "AttachmentStrip", "Banner", "QuoteBlock", "Autocomplete"] {
        assert!(km.bindings().any(|b| b.context == ctx), "{ctx} has bindings");
    }
    // Kept shortcuts resolve to their standard command in every context; Cmd-Shift-C in Compose is the declared override.
    for ctx in ["List", "Reader", "Screener", "SearchText", "Palette", "Overlay"] {
        assert_eq!(res(&km, ctx, "cmd-q").as_deref(), Some("app.quit"));
        assert_eq!(res(&km, ctx, "cmd-w").as_deref(), Some("window.close"));
        assert_eq!(res(&km, ctx, "cmd-h").as_deref(), Some("app.hide"));
    }
    assert_eq!(res(&km, "Compose", "cmd-shift-c").as_deref(), Some("riffle.compose.cc"));
}

#[test]
fn key_32_crossref_passes() {
    let out = script(&["--crossref"]);
    let line = out.lines().find(|l| l.starts_with("CROSSREF")).expect("CROSSREF line");
    assert!(line.contains("unknown_ids=0") && line.contains("registry_errors=0") && line.contains("menu_mismatch=0") && line.ends_with("RESULT=PASS"), "{line}");
    let keys: usize = line.split_whitespace().find_map(|w| w.strip_prefix("menu_keys=")).unwrap().parse().unwrap();
    assert!(keys > 0);
    // Every riffle.* id the app knows is in 09.
    for id in commands::registry().keys() {
        assert!(riffle_app::keymap::known_commands().contains(id), "{id}");
    }
}

fn palette_entries(km: &Keymap) -> Vec<Entry> {
    commands::registry()
        .values()
        .filter(|i| i.in_palette() && !commands::UNSHIPPED.contains(&i.id.as_str()))
        .map(|i| {
            let mut e = Entry::command(&i.id, &i.title, &i.aliases);
            e.shortcut = km.shortcut_label(&i.id);
            e
        })
        .collect()
}

fn first(entries: &[Entry], q: &str) -> String {
    let r = palette::rank(entries, q, &Usage::default(), 0);
    entries[r[0].index].title.clone()
}

#[test]
fn key_01_every_command_found_by_exact_title() {
    let km = Keymap::defaults(Platform::Mac, Preset::Riffle);
    let entries = palette_entries(&km);
    assert!(entries.len() > 100);
    for e in &entries {
        let r = palette::rank(&entries, &e.title, &Usage::default(), 0);
        assert!(r.iter().any(|x| entries[x.index].key() == e.key()), "{} not found", e.title);
    }
    // Commands with no default key are reachable too.
    assert!(entries.iter().any(|e| e.shortcut.is_none()));
}

#[test]
fn key_10_ranking_is_deterministic() {
    let km = Keymap::defaults(Platform::Mac, Preset::Riffle);
    let entries = palette_entries(&km);
    let mut usage = Usage::default();
    usage.record("riffle.done", 0);
    usage.record("riffle.star", 500);
    assert_eq!(first(&entries, "sad"), commands::title("riffle.send_and_done"));
    let r = palette::rank(&entries, "rep", &usage, 1000);
    let titles: Vec<String> = r.iter().map(|x| entries[x.index].title.clone()).collect();
    let reply = titles.iter().position(|t| t == &commands::title("riffle.reply")).unwrap();
    let all = titles.iter().position(|t| t == &commands::title("riffle.reply_all")).unwrap();
    assert!(reply < all, "{titles:?}");
    for _ in 0..100 {
        let again: Vec<String> = palette::rank(&entries, "rep", &usage, 1000).iter().map(|x| entries[x.index].title.clone()).collect();
        assert_eq!(again, titles);
    }
}

#[test]
fn key_11_aliases_put_done_first_for_archive() {
    let km = Keymap::defaults(Platform::Mac, Preset::Riffle);
    let entries = palette_entries(&km);
    assert_eq!(first(&entries, "archive"), commands::title("riffle.done"));
}

#[test]
fn key_12_palette_shows_user_override_shortcut() {
    let src = r#"[{"context":"Mail","bindings":{"d":"riffle.done","e":null}}]"#;
    let (km, issues) = user::build(Platform::Mac, Preset::Riffle, Some(src)).unwrap();
    assert!(issues.is_empty());
    let entries = palette_entries(&km);
    let done = entries.iter().find(|e| e.key() == "riffle.done").unwrap();
    assert_eq!(done.shortcut.as_deref(), Some("D"));
}

#[test]
fn key_13_palette_query_under_16ms_with_2000_entries() {
    let km = Keymap::defaults(Platform::Mac, Preset::Riffle);
    let mut entries = palette_entries(&km);
    let mut i = 0;
    while entries.len() < 2000 {
        entries.push(Entry::command(&format!("label.{i}"), &format!("Label {i} Project folder"), &[]));
        i += 1;
    }
    let mut times = Vec::new();
    for q in ["d", "do", "don", "reply", "lab", "label 19", "proj", "zzz", "sad", "raw"].iter().cycle().take(100) {
        let t = Instant::now();
        let _ = palette::rank(&entries, q, &Usage::default(), 0);
        times.push(t.elapsed());
    }
    times.sort();
    let p95 = times[94];
    eprintln!("key_13 palette p95 {p95:?} at {} entries", entries.len());
    assert!(p95 < Duration::from_millis(16), "p95 {p95:?}");
}

#[test]
fn mnu_15_palette_lists_raw_source_with_platform_shortcut() {
    for (p, want) in [(Platform::Mac, "⌥⌘U"), (Platform::Windows, "Ctrl+U")] {
        let km = Keymap::defaults(p, Preset::Riffle);
        let entries = palette_entries(&km);
        let r = palette::rank(&entries, "raw", &Usage::default(), 0);
        let e = &entries[r[0].index];
        assert_eq!(e.title, "Raw Source");
        assert_eq!(e.shortcut.as_deref(), Some(want), "{p:?}");
    }
}

#[test]
fn key_15_user_file_overrides_and_unbinds() {
    let src = r#"// my keys
    [{"context":"List","bindings":{"d":"riffle.done"}},{"context":"Mail","bindings":{"e":null}}]"#;
    let (km, issues) = user::build(Platform::Mac, Preset::Riffle, Some(src)).unwrap();
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(res(&km, "List", "d").as_deref(), Some("riffle.done"));
    assert_eq!(res(&km, "List", "e"), None);
    let def = Keymap::defaults(Platform::Mac, Preset::Riffle);
    let changed: Vec<_> = def.fixture().into_iter().flat_map(|(c, b)| b.into_iter().map(move |(k, v)| (c.clone(), k, v))).filter(|(c, k, v)| km.get(c, k) != Some(v.as_str())).collect();
    assert_eq!(changed, vec![("Mail".to_string(), "e".to_string(), "riffle.done".to_string())]);
    assert_eq!(km.len(), def.len());
}

#[test]
fn key_16_malformed_file_keeps_old_keymap_and_banners_line() {
    let dir = std::env::temp_dir().join(format!("riffle-key16-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("keymap.json");
    std::fs::write(&path, r#"[{"context":"List","bindings":{"d":"riffle.done"}}]"#).unwrap();
    let mut f = KeymapFile::new(&path, Platform::Mac, Preset::Riffle);
    assert_eq!(f.keymap.get("List", "d"), Some("riffle.done"));
    std::thread::sleep(Duration::from_millis(20));
    std::fs::write(&path, "[\n  {\"context\": \"List\",\n   \"bindings\": {\"d\" \"riffle.done\"}}\n]").unwrap();
    assert!(f.poll());
    assert_eq!(f.issues.len(), 1);
    let banner = f.issues[0].banner_text();
    assert!(banner.contains("line 3"), "{banner}");
    assert_eq!(f.keymap.get("List", "d"), Some("riffle.done"), "old bindings still work");
    std::thread::sleep(Duration::from_millis(20));
    std::fs::write(&path, r#"[{"context":"List","bindings":{"d":"riffle.star"}}]"#).unwrap();
    assert!(f.poll());
    assert!(f.issues.is_empty());
    assert_eq!(f.keymap.get("List", "d"), Some("riffle.star"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn key_18_unmodified_keys_match_by_produced_character() {
    // German layout: Shift-ß types "?".
    let k = gpui::Keystroke { modifiers: gpui::Modifiers { shift: true, ..Default::default() }, key: "ß".into(), key_char: Some("?".into()) };
    let s = Stroke::from_gpui(&k);
    let km = Keymap::defaults(Platform::Mac, Preset::Riffle);
    let mut c = ChordState::default();
    match c.press(&km, "List", s, Instant::now()) {
        KeyOutcome::Run { command, .. } => assert_eq!(command, "riffle.shortcuts"),
        o => panic!("{o:?}"),
    }
}

#[test]
fn key_19_send_without_modifier_is_rejected_with_banner() {
    let src = r#"[{"context":"Compose","bindings":{"s":"riffle.send"}}]"#;
    let (km, issues) = user::build(Platform::Mac, Preset::Riffle, Some(src)).unwrap();
    assert_eq!(km.get("Compose", "s"), None);
    assert_eq!(issues.len(), 1);
    assert!(issues[0].banner_text().contains("Send requires a modifier"), "{}", issues[0].banner_text());
}

#[test]
fn key_20_superhuman_differs_in_exactly_five_mail_keys() {
    let a = Keymap::defaults(Platform::Mac, Preset::Riffle).fixture();
    let b = Keymap::defaults(Platform::Mac, Preset::Superhuman).fixture();
    let mut diff = std::collections::BTreeSet::new();
    for ctx in a.keys().chain(b.keys()) {
        let (x, y) = (a.get(ctx).cloned().unwrap_or_default(), b.get(ctx).cloned().unwrap_or_default());
        for k in x.keys().chain(y.keys()) {
            if x.get(k) != y.get(k) {
                diff.insert((ctx.clone(), k.clone()));
            }
        }
    }
    let want: std::collections::BTreeSet<_> = ["h", "i", "shift-u", "u", "z"].iter().map(|k| ("Mail".to_string(), k.to_string())).collect();
    assert_eq!(diff, want);
}

#[test]
fn key_21_recording_warns_on_conflict_chord_and_reserved() {
    let km = Keymap::defaults(Platform::Mac, Preset::Riffle);
    let w = recording_warnings(&km, "Mail", &KeySeq::parse("s").unwrap(), "riffle.mute");
    assert!(w.iter().any(|x| x == "S is Star in Mail"), "{w:?}");
    let w = recording_warnings(&km, "Mail", &KeySeq::parse("g").unwrap(), "riffle.mute");
    assert!(w.iter().any(|x| x == "G starts a chord"), "{w:?}");
    let w = recording_warnings(&km, "Mail", &KeySeq::parse("cmd-alt-d").unwrap(), "riffle.mute");
    assert!(w.iter().any(|x| x.starts_with("macOS reserves")), "{w:?}");
}

#[test]
fn key_24_fallback_to_parent_contexts() {
    let km = Keymap::defaults(Platform::Mac, Preset::Riffle);
    assert_eq!(res(&km, "Screener", "j").as_deref(), Some("riffle.next"));
    assert_eq!(res(&km, "Screener", "e").as_deref(), Some("riffle.done"));
    assert_eq!(res(&km, "AttachmentStrip", "e").as_deref(), Some("riffle.done"));
}
