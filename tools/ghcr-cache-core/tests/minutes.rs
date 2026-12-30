use ghcr_cache_core::Minutes;

#[test]
fn a_minute_without_requests_is_a_zero() {
    let mut minutes = Minutes::new();
    minutes.add(5, false);
    minutes.add(59, true);
    minutes.add(130, false);
    assert_eq!(minutes.json(185), "[[2,1],[0,0],[1,0],[0,0]]");
}

#[test]
fn only_the_last_hour_is_kept() {
    let mut minutes = Minutes::new();
    minutes.add(0, false);
    minutes.add(60, true);
    let hour = minutes.json(60 * 60);
    assert!(hour.starts_with("[[1,1],[0,0]"), "{hour}");
    assert_eq!(hour.matches("],[").count(), 59);
    let empty = minutes.json(60 * 60 * 24 * 365);
    assert!(!empty.contains('1'), "{empty}");
}
