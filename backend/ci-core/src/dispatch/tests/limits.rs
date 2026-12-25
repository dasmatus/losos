//! Sizes, times and names a job keeps to.

use crate::dispatch::{Cap, DesktopWait, Handover};
use core::time::Duration;
use serde_json::json;

#[test]
fn a_log_is_cut_once_where_it_is_full() {
    let full = Cap::LogBytes.get();
    assert_eq!(Cap::log_piece(0, b"hello"), Some((&b"hello"[..], false)));
    assert_eq!(
        Cap::log_piece(full - 5, b"hello"),
        Some((&b"hello"[..], false))
    );
    assert_eq!(Cap::log_piece(full - 2, b"hello"), Some((&b"he"[..], true)));
    assert_eq!(Cap::log_piece(full, b"hello"), None);
    // The note that says it was cut goes over the limit.
    assert_eq!(Cap::log_piece(full + 46, b"hello"), None);
}

#[test]
fn runs_are_kept_for_thirty_days() {
    assert_eq!(Cap::runs_kept_since(30 * 86_400 + 7), 7);
}

#[test]
fn a_computer_has_a_day_to_ask_and_two_minutes_to_report() {
    let wait = DesktopWait {
        computer: "reception",
    };
    assert_eq!(wait.unasked(86_400), None);
    assert_eq!(
        wait.unasked(86_401).unwrap(),
        "reception did not ask for this job in a day."
    );
    assert_eq!(wait.silent(Duration::from_secs(120)), None);
    assert_eq!(
        wait.silent(Duration::from_millis(120_001)).unwrap(),
        "reception stopped reporting on this job."
    );
}

#[test]
fn the_edge_takes_short_titles_and_times() {
    assert_eq!(Handover::edge_title("CI", "test (1)"), "CI / test (1)");
    let long = Handover::edge_title("CI", &"\u{e9}".repeat(300));
    assert_eq!(long.chars().count(), 200);
    assert_eq!(Handover::edge_seconds(0), 60);
    assert_eq!(Handover::edge_seconds(5), 300);
    assert_eq!(Handover::edge_seconds(u32::MAX), 6 * 3600);
}

#[test]
fn a_payload_says_how_long_its_job_may_take() {
    assert_eq!(Handover::seconds(&json!({ "timeoutMinutes": 5 })), 300);
    assert_eq!(Handover::seconds(&json!({})), 6 * 3600);
    assert_eq!(
        Handover::seconds(&json!({ "timeoutMinutes": "5" })),
        6 * 3600
    );
}

#[test]
fn a_report_names_its_job_in_one_spelling() {
    assert_eq!(Handover::job_id("17"), Ok(17));
    for bad in ["", "0", "017", "-1", "+1", " 1", "1/../2"] {
        assert_eq!(
            Handover::job_id(bad).unwrap_err(),
            "invalid job id",
            "{bad}"
        );
    }
    assert!(Handover::job_id("99999999999999999999").is_err());
}
