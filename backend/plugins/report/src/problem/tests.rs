use super::super::known::Known;
use super::*;
use crate::System;
use alloc::{borrow::ToOwned, format, vec};

mod rebuild;

fn crash() -> Problem {
    Problem {
        kind: Kind::Crashed,
        unit: Some("losos-cloud.service".into()),
        process: None,
        signal: Some("SEGV".into()),
        result: None,
    }
}

#[test]
fn instances_and_numbers_are_one_problem() {
    let a = Problem {
        kind: Kind::Failed,
        unit: Some("losos-rebuild-20261029030000-812-1.service".into()),
        process: None,
        signal: None,
        result: Some("exit-code".into()),
    };
    let b = Problem {
        unit: Some("losos-rebuild-20261030030000-77-1.service".into()),
        ..a.clone()
    };
    assert_eq!(a.fingerprint(), b.fingerprint());
    let c = Problem {
        unit: Some("losos-app-immich.service".into()),
        ..a.clone()
    };
    let d = Problem {
        unit: Some("losos-app-jellyfin.service".into()),
        ..a.clone()
    };
    assert_eq!(c.fingerprint(), d.fingerprint());
    assert_ne!(a.fingerprint(), c.fingerprint());
    assert_eq!(crash_signal("11"), Some("SEGV"));
    assert_eq!(crash_signal("SIGABRT"), Some("ABRT"));
    assert_eq!(crash_signal("TERM"), None);
    assert_eq!(crash_signal("15"), None);
}

#[test]
fn a_report_says_what_and_when_and_fits_on_github() {
    let system = System {
        release: "v0.6.1, x86_64".into(),
        ..System::default()
    };
    let evidence = Evidence::build()
        .state(vec!["ActiveState=failed".into(), "Result=core-dump".into()])
        .journal(
            (0..400)
                .map(|i| format!("line {i} kitchen.local {}", "x".repeat(300)))
                .collect(),
        )
        .count(3)
        .first(1_761_706_800)
        .last(1_761_710_400)
        .rebuild(None)
        .done();
    let report = crash().report(&system, &evidence, &["kitchen".into()]);
    assert!(report
        .title
        .starts_with("losos-cloud.service crashed (SIGSEGV) ["));
    assert!(report.title.ends_with(&format!("[{}]", report.fingerprint)));
    assert!(report
        .body
        .contains("The main process of **losos-cloud.service** crashed with SIGSEGV."));
    assert!(report.body.contains(
        "It happened 3 times, first at 2025-10-29 03:00 UTC and last at 2025-10-29 04:00 UTC."
    ));
    assert!(report.body.contains("| Unit | losos-cloud.service |"));
    assert!(report.body.contains("Result=core-dump"));
    assert!(report.body.contains("earlier lines left out"));
    assert!(report.body.contains("[name].local"));
    assert!(!report.body.contains("kitchen"));
    assert!(report.body.len() < 65_536);
}

#[test]
fn a_box_named_box_keeps_the_words_around_its_log() {
    let evidence = Evidence::build()
        .state(vec!["ActiveState=failed".into()])
        .journal(vec!["eva-sync on box: matus asked 192.168.1.20".into()])
        .count(1)
        .first(1_761_706_800)
        .last(1_761_706_800)
        .rebuild(None)
        .done();
    let names = ["box".to_owned(), "matus".to_owned()];
    let report = crash().report(&System::default(), &evidence, &names);
    assert!(report
        .body
        .contains("eva-sync on [name]: [name] asked [IP]"));
    assert!(report.body.contains("Sent from a LosOS box."));
    assert!(!report.body.contains("matus") && !report.body.contains("on box"));
}

#[test]
fn only_a_failed_unit_can_be_documented() {
    let evidence = Evidence::default().with_journal(vec![
        "error: writing to file: No space left on device".into(),
    ]);
    let failed = Problem {
        kind: Kind::Failed,
        result: Some("exit-code".into()),
        ..crash()
    };
    assert_eq!(
        documented(&failed, &evidence).map(Known::into_id),
        Some("out-of-room".to_owned())
    );
    assert_eq!(documented(&crash(), &evidence), None);
}

#[test]
fn a_box_that_stood_still_has_its_page() {
    let still = Problem {
        kind: Kind::StoodStill,
        unit: None,
        process: None,
        signal: None,
        result: None,
    };
    assert_eq!(Kind::parse(still.kind.as_str()), Some(Kind::StoodStill));
    assert!(still.title().starts_with("The box stood still ["));
    assert_eq!(
        documented(&still, &Evidence::default()).map(Known::into_page),
        Some("troubleshooting/stood-still".to_owned())
    );
}

#[test]
fn times_read_as_utc() {
    assert_eq!(utc(0), "1970-01-01 00:00 UTC");
    assert_eq!(utc(1_793_246_400), "2026-10-29 04:00 UTC");
    assert_eq!(utc(951_782_400), "2000-02-29 00:00 UTC");
}
