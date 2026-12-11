//! Rules-engine requirements from 08: REQ-AGT-23, REQ-AGT-24, REQ-AGT-25.

mod common;
use common::*;
use riffle_core::{Label, MailClass};
use riffle_rules::*;
use std::time::Instant;

/// Parse the labelled Patrick-style fixture (tests/fixtures/patrick-100.txt).
fn patrick_100() -> Vec<(MailClass, MailItem)> {
    let src = include_str!("fixtures/patrick-100.txt");
    src.lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('|').map(str::trim).collect();
            assert!(f.len() >= 6, "bad fixture line: {l}");
            let expected = riffle_rules::classname::parse(f[0]).unwrap_or_else(|| panic!("bad class in {l}"));
            let mut it = mail(f[1], f[2], f[3]);
            for h in f[4].split(";;").map(str::trim).filter(|h| !h.is_empty()) {
                let (n, v) = h.split_once(':').unwrap_or_else(|| panic!("bad header {h}"));
                it = it.h(n.trim(), v.trim());
            }
            if f[5] != "-" && !f[5].is_empty() {
                it = it.dkim(f[5]);
            }
            for flag in f.get(6).copied().unwrap_or("").split(',').map(str::trim).filter(|s| !s.is_empty()) {
                it = match flag.split_once(':') {
                    Some(("cat", c)) => it.cat(c),
                    Some(("attach", a)) => it.attach(a),
                    None if flag == "dmarc_fail" => it.dmarc_fail(),
                    None if flag == "important" => it.label(Label::Important),
                    _ => panic!("bad flag {flag}"),
                };
            }
            (expected, it)
        })
        .collect()
}

/// Packs alone: no user rules, no memory; Patrick's known contacts are
/// screened in.
fn packs_ctx() -> ClassifyContext {
    ClassifyContext { thread_override: None, screened_in: true, screener_on: true }
}

#[test]
fn agt_23_two_hundred_messages_offline_under_200ms_one_class_label_each_with_stage() {
    // The crate has no network or model dependency at all.
    let manifest = include_str!("../Cargo.toml");
    for banned in ["reqwest", "hyper", "tokio", "ureq", "riffle-agent", "riffle-mcp", "riffle-gmail", "riffle-sync"] {
        assert!(!manifest.contains(banned), "riffle-rules must not depend on {banned}");
    }

    let rules = vec![UserRule::class_rule("gh", vec![Condition::From { pattern: "*@github.com".into() }], MailClass::Notification)];
    let mut memory = SenderMemory::default();
    memory.remember(&"acct".into(), SenderKey::Address("hi@indie.example".into()), MailClass::Marketing);
    let p = Pipeline::new(&rules, memory, PackSet::shipped()).unwrap();

    let mut batch: Vec<(MailItem, ClassifyContext)> = vec![];
    for round in 0..2 {
        for (i, (_, mut it)) in patrick_100().into_iter().enumerate() {
            // Give some messages a stale class label, and some threads a
            // user override, so stage 1 and label replacement are exercised.
            if i % 7 == 0 {
                it.message.labels.insert(Label::Class(MailClass::Marketing));
            }
            let ctx = if round == 1 && i % 10 == 0 {
                ClassifyContext { thread_override: Some(MailClass::Important), ..packs_ctx() }
            } else {
                packs_ctx()
            };
            batch.push((it, ctx));
        }
    }
    assert_eq!(batch.len(), 200);

    let start = Instant::now();
    let results: Vec<(Classification, riffle_core::LabelDelta)> = batch
        .iter()
        .map(|(it, ctx)| {
            let c = p.classify(it, ctx);
            let d = c.class_delta(&it.message);
            (c, d)
        })
        .collect();
    let elapsed = start.elapsed();
    assert!(elapsed.as_millis() < 200, "200 messages took {elapsed:?}");

    let mut stages = std::collections::BTreeSet::new();
    for ((it, _), (c, d)) in batch.iter().zip(&results) {
        let mut labels = it.message.labels.clone();
        d.apply(&mut labels);
        let class_labels: Vec<_> = labels.iter().filter(|l| matches!(l, Label::Class(_))).collect();
        assert_eq!(class_labels, vec![&Label::Class(c.class)], "{}", it.message.subject);
        assert!(matches!(c.stage.number(), 1..=5 | 7 | 8), "stage {:?}", c.stage);
        stages.insert(c.stage.number());
    }
    for s in [1, 2, 3, 4, 5, 7, 8] {
        assert!(stages.contains(&s), "stage {s} never decided: {stages:?}");
    }
}

#[test]
fn agt_24_shipped_packs_agree_85_percent_and_never_bury_critical() {
    let p = Pipeline::shipped();
    let fixture = patrick_100();
    assert_eq!(fixture.len(), 100);
    let mut agree = 0;
    let mut misses = vec![];
    for (want, it) in &fixture {
        let got = p.classify(it, &packs_ctx());
        if got.class == *want {
            agree += 1;
        } else {
            misses.push(format!("{} → {:?} ({}), wanted {:?}", it.message.subject, got.class, got.reason, want));
        }
        if *want == MailClass::Critical {
            assert!(
                matches!(got.class, MailClass::Critical | MailClass::Important),
                "critical fixture '{}' placed in {:?}",
                it.message.subject,
                got.class
            );
        }
    }
    eprintln!("agreement {agree}/100; misses:\n  {}", misses.join("\n  "));
    assert!(agree >= 85, "agreement {agree}% < 85%:\n{}", misses.join("\n"));
    // Riffle ships no class rules of its own: the shipped pipeline has none.
    assert_eq!(p.rules().count(), 0);
}

#[test]
fn agt_24_docusign_lookalike_with_dmarc_fail_is_important_with_warning() {
    let p = Pipeline::shipped();
    let lookalike = mail("DocuSign", "dse@docusign.net", "Please DocuSign: Invoice_993.pdf").dkim("docusign.net").dmarc_fail();
    let got = p.classify(&lookalike, &packs_ctx());
    assert_eq!(got.class, MailClass::Important);
    assert_ne!(got.class, MailClass::Critical);
    assert!(got.auth_warning);
    assert!(got.reason.contains(LOOKALIKE_WARNING), "{}", got.reason);
    // Even with an aligned passing DKIM signature, DMARC fail vetoes.
    let mut signed_but_dmarc_fail = lookalike.clone();
    signed_but_dmarc_fail.auth = AuthResults::dkim_pass("docusign.net");
    signed_but_dmarc_fail.auth.dmarc = AuthVerdict::Fail;
    let got = p.classify(&signed_but_dmarc_fail, &packs_ctx());
    assert_eq!((got.class, got.auth_warning), (MailClass::Important, true));
    // A lookalike domain claiming DocuSign in its display name too.
    let got = p.classify(&mail("DocuSign Electronic Signature", "sign@secure-docs.example", "Please DocuSign: payroll"), &packs_ctx());
    assert_eq!((got.class, got.auth_warning), (MailClass::Important, true));
}

#[test]
fn agt_25_dry_run_lists_matching_cached_messages_and_changes_nothing() {
    let p = Pipeline::shipped();
    let mut cached = vec![
        mail("Vercel", "notifications@vercel.com", "Deployed site").h("List-Id", "Vercel <deploys.vercel.com>").dkim("vercel.com").date(NOW - 2 * DAY),
        mail("Vercel", "notifications@vercel.com", "Failed production deployment").h("List-Id", "<deploys.vercel.com>").dkim("vercel.com").date(NOW - 5 * DAY),
        mail("Vercel", "notifications@vercel.com", "Old deploy").h("List-Id", "<deploys.vercel.com>").dkim("vercel.com").date(NOW - 45 * DAY),
        mail("Jane", "jane@client-a.example", "lunch").date(NOW - DAY),
        mail("Other list", "x@lists.example", "digest").h("List-Id", "<other.lists.example>").date(NOW - DAY),
    ];
    // Give each cached message its current class label, as the store has it.
    for it in &mut cached {
        let c = p.classify(it, &packs_ctx());
        c.class_delta(&it.message).apply(&mut it.message.labels);
    }
    let before = cached.clone();

    let rule = UserRule::class_rule(
        "new",
        vec![Condition::Header { name: "List-Id".into(), contains: Some("vercel".into()), regex: None }],
        MailClass::Notification,
    );
    assert_eq!(rule.display_name(), "List-Id contains vercel → Notifications");
    let report = p.dry_run(&rule, &cached, NOW, |_| packs_ctx()).unwrap();

    assert_eq!(report.scanned, 4, "the 45-day-old message is outside the 30-day window");
    let subjects: Vec<&str> = report.hits.iter().map(|h| h.subject.as_str()).collect();
    assert_eq!(subjects, vec!["Deployed site", "Failed production deployment"]);
    let failed = &report.hits[1];
    assert_eq!(failed.current_class, Some(MailClass::Important));
    assert_eq!(failed.new_class, MailClass::Notification);
    assert!(failed.class_changes());
    let deployed = &report.hits[0];
    assert_eq!(deployed.current_class, Some(MailClass::Notification));
    assert!(!deployed.class_changes());
    assert_eq!(report.changed(), 1);

    // Saving nothing leaves every label unchanged, and the pipeline itself
    // did not gain the rule.
    assert_eq!(cached, before);
    assert_eq!(p.rules().count(), 0);
}
