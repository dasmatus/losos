use super::*;

#[test]
fn a_slow_look_rests_longer_and_a_failure_a_minute() {
    let rest = |millis, failed| Watch::rest(Duration::from_millis(millis), failed).as_secs();
    assert_eq!(rest(5, false), 10);
    assert_eq!(rest(2_000, false), 40);
    assert_eq!(rest(120_000, false), 600);
    assert_eq!(rest(5, true), 60);
}
