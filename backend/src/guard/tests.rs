use super::*;

fn address() -> &'static str {
    "192.168.1.9"
}

#[test]
fn free_failures_are_not_delayed_then_delay_grows() {
    let t = Throttle::default();
    let now = Instant::now();
    for _ in 0..FREE_FAILURES {
        assert!(t.check(address(), now).is_ok());
        t.record_failure(address(), now);
    }
    // Sixth failure is the first to be penalised: 1s, then 2s.
    assert_eq!(t.check(address(), now), Ok(()));
    t.record_failure(address(), now);
    assert_eq!(t.check(address(), now), Err(Duration::from_secs(1)));
    assert!(t.check(address(), now + Duration::from_secs(1)).is_ok());
    t.record_failure(address(), now + Duration::from_secs(1));
    assert_eq!(
        t.check(address(), now + Duration::from_secs(1)),
        Err(Duration::from_secs(2))
    );
}

#[test]
fn delay_is_capped_and_other_sources_are_unaffected() {
    let t = Throttle::default();
    let now = Instant::now();
    for _ in 0..40 {
        t.record_failure(address(), now);
    }
    assert_eq!(t.check(address(), now), Err(MAX_DELAY));
    assert!(t.check("192.168.1.10", now).is_ok());
}

#[test]
fn success_clears_the_history() {
    let t = Throttle::default();
    let now = Instant::now();
    for _ in 0..=FREE_FAILURES {
        t.record_failure(address(), now);
    }
    assert!(t.check(address(), now).is_err());
    t.record_success(address());
    assert!(t.check(address(), now).is_ok());
}

#[test]
fn tracked_sources_are_bounded() {
    let t = Throttle::default();
    let now = Instant::now();
    for i in 0..MAX_TRACKED + 50 {
        t.record_failure(&format!("10.0.{}.{}", i / 256, i % 256), now);
    }
    assert!(t.sources.lock().unwrap().len() <= MAX_TRACKED);
}

#[test]
fn retry_after_rounds_up() {
    assert_eq!(retry_after_secs(Duration::from_millis(200)), 1);
    assert_eq!(retry_after_secs(Duration::from_secs(3)), 3);
    assert_eq!(retry_after_secs(Duration::from_millis(2500)), 3);
}

#[test]
fn audit_line_is_one_json_object_per_line_without_extras() {
    let line = audit_line(
        "2026-09-30T00:00:00+00:00",
        "/api/apply",
        "ok",
        "192.168.1.9",
    );
    assert!(line.ends_with('\n') && line.matches('\n').count() == 1);
    let v: serde_json::Value = serde_json::from_str(line.trim_end()).unwrap();
    assert_eq!(v["route"], "/api/apply");
    assert_eq!(v["outcome"], "ok");
    assert_eq!(v["remote"], "192.168.1.9");
    assert_eq!(v.as_object().unwrap().len(), 4);
}

#[test]
fn audit_line_names_the_caller_once_known() {
    let line = audit_line_as("t", "/api/grow", "forbidden", "192.168.1.9", Some("eva"));
    let v: serde_json::Value = serde_json::from_str(line.trim_end()).unwrap();
    assert_eq!(v["who"], "eva");
    assert_eq!(v.as_object().unwrap().len(), 5);
}
