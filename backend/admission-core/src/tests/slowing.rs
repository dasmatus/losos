//! Wrong tries, and the log's lines.

use alloc::format;
use core::time::Duration;

use serde_json::Value;

use crate::audit::Line;
use crate::throttle::{Attempts, Wait};

fn secs(secs: u64) -> Duration {
    Duration::from_secs(secs)
}

fn failed(times: u32) -> Attempts<Duration> {
    let mut attempts = Attempts::default();
    for _ in 0..times {
        attempts.fail("192.168.1.9", secs(5));
    }
    attempts
}

#[test]
fn ten_tries_are_free_and_then_each_waits_twice_as_long() {
    assert_eq!(failed(10).check("192.168.1.9", secs(5)), Ok(()));
    let mut attempts = failed(11);
    assert_eq!(attempts.check("192.168.1.9", secs(5)), Err(secs(1)));
    assert_eq!(attempts.check("192.168.1.9", secs(6)), Ok(()));
    attempts.fail("192.168.1.9", secs(6));
    assert_eq!(attempts.check("192.168.1.9", secs(6)), Err(secs(2)));
}

#[test]
fn the_wait_is_capped_and_is_one_sources_own() {
    let attempts = failed(40);
    assert_eq!(attempts.check("192.168.1.9", secs(5)), Err(secs(300)));
    assert_eq!(attempts.check("192.168.1.10", secs(5)), Ok(()));
}

#[test]
fn a_right_answer_clears_the_count() {
    let mut attempts = failed(20);
    attempts.succeed("192.168.1.9");
    assert_eq!(attempts.check("192.168.1.9", secs(5)), Ok(()));
}

#[test]
fn the_sources_kept_are_bounded_and_the_oldest_goes_first() {
    let mut attempts = failed(11);
    for number in 0..1100u64 {
        attempts.fail(&format!("10.0.0.{number}"), secs(6 + number));
    }
    assert_eq!(attempts.tracked(), 1024);
    assert_eq!(attempts.check("192.168.1.9", secs(5)), Ok(()));
}

#[test]
fn a_wait_is_rounded_up_to_whole_seconds() {
    for (wait, said) in [(200, 1), (3000, 3), (2500, 3), (0, 1)] {
        assert_eq!(Wait::secs(Duration::from_millis(wait)), said);
    }
}

#[test]
fn a_log_line_is_one_json_object_naming_the_caller_once_known() {
    let line = |who| {
        Line::build()
            .at("2026-09-30T00:00:00+00:00")
            .route("/api/apply")
            .outcome("ok")
            .remote("192.168.1.9")
            .who(who)
            .done()
            .text()
    };
    let text = line(None);
    assert!(text.ends_with('\n') && text.matches('\n').count() == 1);
    let nobody: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(nobody.as_object().unwrap().len(), 4);
    let eva: Value = serde_json::from_str(&line(Some("eva"))).unwrap();
    assert_eq!(
        (&eva["who"], &eva["route"]),
        (&"eva".into(), &"/api/apply".into())
    );
}

#[test]
fn an_outcome_goes_by_the_status() {
    let said = [200, 409, 500, 302].map(Line::outcome_of);
    assert_eq!(said, ["ok", "rejected", "error", "error"]);
}
