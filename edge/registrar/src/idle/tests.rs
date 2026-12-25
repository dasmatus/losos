use super::*;

#[test]
fn loadavg_is_divided_by_the_cpu_count() {
    // The kernel reports absolute load; a four-core box at 2.00 is half
    // committed, not "twice as busy as a threshold of 1".
    let l = parse_loadavg("2.00 1.50 1.20 2/512 1234", 4).unwrap();
    assert!((l - 0.5).abs() < f64::EPSILON);
}

#[test]
fn a_zero_cpu_count_does_not_divide_by_zero() {
    // available_parallelism should never return 0, but the arithmetic here
    // is the kind that produces inf and then compares as "idle".
    let l = parse_loadavg("1.00 1.00 1.00 1/1 1", 0).unwrap();
    assert!(l.is_finite());
    assert!((l - 1.0).abs() < f64::EPSILON);
}

#[test]
fn junk_is_none_rather_than_a_number() {
    assert!(parse_loadavg("", 1).is_none());
    assert!(parse_loadavg("not-a-number 1 1", 1).is_none());
    assert!(parse_loadavg("-1.0 1 1", 1).is_none());
    assert!(parse_loadavg("nan 1 1", 1).is_none());
    assert!(parse_loadavg("inf 1 1", 1).is_none());
}

#[test]
fn the_threshold_is_exclusive_so_zero_means_never() {
    assert!(!is_idle(0.0, 0.0), "threshold 0 must mean never idle");
    assert!(is_idle(0.0, 0.01));
    assert!(is_idle(0.24, DEFAULT_LOAD_THRESHOLD));
    assert!(!is_idle(0.25, DEFAULT_LOAD_THRESHOLD));
    assert!(!is_idle(4.0, DEFAULT_LOAD_THRESHOLD));
}
