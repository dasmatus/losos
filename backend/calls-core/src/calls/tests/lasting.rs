//! When a call is over, and that a room has one at a time.

use super::*;

#[test]
fn a_room_holds_one_call_at_a_time() {
    let mut calls = Sample::book("b");
    let now = Sample::now();
    assert_eq!(
        calls.create(
            Sample::call(1),
            Sample::user("@m:b"),
            Sample::home(),
            BTreeSet::new(),
            true,
            now
        ),
        Ok((Sample::call(1), true))
    );
    // Eva starts one too, before anyone is in: she gets Matus's call,
    // and is let into it.
    assert_eq!(
        calls.create(
            Sample::call(2),
            Sample::user("@eva:b"),
            Sample::home(),
            BTreeSet::new(),
            true,
            now
        ),
        Ok((Sample::call(1), false))
    );
    assert!(calls.get(&Sample::call(2)).is_none());
    assert!(calls
        .admit(&Sample::call(1), 1, Sample::user("@eva:b"), "D", now)
        .is_ok());
    assert_eq!(
        calls.create(
            Sample::call(3),
            Sample::user("@m:b"),
            &Sample::room(3),
            BTreeSet::new(),
            true,
            now
        ),
        Ok((Sample::call(3), true))
    );
    // Once it has emptied the call is over, and the room gets a new one.
    calls.leave(1, now);
    assert_eq!(
        calls.create(
            Sample::call(4),
            Sample::user("@m:b"),
            Sample::home(),
            BTreeSet::new(),
            true,
            now
        ),
        Ok((Sample::call(4), true))
    );
}

#[test]
fn unjoined_and_emptied_calls_are_reaped() {
    let mut calls = Sample::book("b");
    let t0 = Sample::now();
    calls
        .create(
            Sample::call(1),
            Sample::user("@m:b"),
            Sample::home(),
            BTreeSet::new(),
            true,
            t0,
        )
        .unwrap();
    calls
        .create(
            Sample::call(2),
            Sample::user("@m:b"),
            &Sample::room(2),
            BTreeSet::new(),
            true,
            t0,
        )
        .unwrap();
    calls
        .admit(&Sample::call(2), 7, Sample::user("@m:b"), "D", t0)
        .unwrap();

    // Nobody joined call 1; call 2 is live.
    calls.reap(t0 + Limits::unjoined_lasts());
    assert!(calls.get(&Sample::call(1)).is_none());
    assert!(calls.get(&Sample::call(2)).is_some());

    // The last member leaves; a reload within Limits::empty_lasts() finds it.
    let t1 = t0 + Limits::unjoined_lasts();
    assert_eq!(calls.leave(7, t1), Some(Sample::call(2)));
    assert_eq!(calls.leave(7, t1), None);
    calls.reap(t1 + Limits::empty_lasts() / 2);
    assert!(calls.get(&Sample::call(2)).is_some());
    calls
        .admit(
            &Sample::call(2),
            8,
            Sample::user("@m:b"),
            "D",
            t1 + Limits::empty_lasts() / 2,
        )
        .unwrap();
    calls.reap(t1 + Limits::empty_lasts() * 3);
    assert!(calls.get(&Sample::call(2)).is_some(), "a member is back in");
    calls.leave(8, t1 + Limits::empty_lasts() * 3);
    calls.reap(t1 + Limits::empty_lasts() * 4);
    assert!(calls.get(&Sample::call(2)).is_none());
}
