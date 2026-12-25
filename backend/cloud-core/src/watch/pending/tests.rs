use super::*;

#[test]
fn a_folder_covers_the_names_below_it() {
    let mut pending = Pending::default();
    let now = Duration::from_secs(9);
    pending.add("a", "x/y".into(), now);
    pending.add("a", "x".into(), now);
    pending.add("a", "xy".into(), now);
    pending.add("b", "x/y".into(), now);
    assert_eq!(
        pending.take(),
        [
            ("a".into(), "x".into()),
            ("a".into(), "xy".into()),
            ("b".into(), "x/y".into())
        ]
    );
    assert!(pending.wait(now).is_none());
}

#[test]
fn waiting_ends_when_quiet_or_after_the_cap() {
    let mut pending = Pending::default();
    let start = Duration::from_secs(9);
    pending.add("a", "f".into(), start);
    assert_eq!(pending.wait(start), Some(Pause::Quiet.length()));
    // Events every half second keep pushing the quiet point out, but
    // never past the cap.
    let late = start + Duration::from_millis(4900);
    pending.add("a", "f".into(), late);
    assert_eq!(pending.wait(late), Some(Duration::from_millis(100)));
    assert_eq!(pending.wait(late * 2), Some(Duration::ZERO));
}
