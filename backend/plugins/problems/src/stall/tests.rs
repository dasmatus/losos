use super::*;

#[test]
fn scans_a_minute_apart_are_no_pause() {
    assert_eq!(Stall::between(1000, 1061), None);
    assert_eq!(Stall::between(1000, 1089), None);
    // The clock was set back.
    assert_eq!(Stall::between(1000, 400), None);
    let stall = Stall::between(1000, 1210).unwrap();
    assert_eq!((stall.from, stall.to), (1000, 1210));
}

#[test]
fn a_pause_covers_its_aftermath_and_no_more() {
    let stall = Stall {
        from: 1000,
        to: 1210,
    };
    assert!(stall.covers(1000) && stall.covers(1210) && stall.covers(1270));
    assert!(!stall.covers(999) && !stall.covers(1271));
}
