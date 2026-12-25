//! Who starts a call, and how many there are.

use super::*;

#[test]
fn only_this_boxs_people_start_calls() {
    let mut calls = Sample::book("mattbox.home.arpa");
    let now = Sample::now();
    assert_eq!(
        calls.create(
            Sample::call(1),
            Sample::user("@eve:elsewhere.example"),
            Sample::home(),
            BTreeSet::new(),
            true,
            now
        ),
        Err(Refusal::NotLocal)
    );
    assert!(calls.is_empty());
    calls
        .create(
            Sample::call(1),
            Sample::user("@matus:mattbox.home.arpa"),
            Sample::home(),
            BTreeSet::new(),
            true,
            now,
        )
        .unwrap();
    assert_eq!(calls.len(), 1);
}

#[test]
fn rooms_and_invites_are_checked() {
    let mut calls = Sample::book("b");
    let now = Sample::now();
    let me = Sample::user("@m:b");
    assert_eq!(
        calls.create(
            Sample::call(1),
            me.clone(),
            "#alias:b",
            BTreeSet::new(),
            true,
            now
        ),
        Err(Refusal::BadRoom)
    );
    let many = (0..=Limits::invited())
        .map(|i| Sample::user(&format!("@u{i}:b")))
        .collect();
    assert_eq!(
        calls.create(Sample::call(1), me, Sample::home(), many, true, now),
        Err(Refusal::TooManyInvited)
    );
}

#[test]
fn someone_who_left_the_room_is_not_let_in_again() {
    let mut calls = Sample::book("b");
    let now = Sample::now();
    calls
        .create(
            Sample::call(1),
            Sample::user("@m:b"),
            Sample::home(),
            Sample::people(&["@eva:b", "@jan:b"]),
            true,
            now,
        )
        .unwrap();
    // Jan leaves the room; Eva asks for the call, with the room's
    // members as the homeserver names them now.
    let again = calls.create(
        Sample::call(2),
        Sample::user("@eva:b"),
        Sample::home(),
        Sample::people(&["@m:b", "@eva:b"]),
        true,
        now,
    );
    assert_eq!(again, Ok((Sample::call(1), false)));
    assert!(calls
        .admit(&Sample::call(1), 1, Sample::user("@m:b"), "D", now)
        .is_ok());
    assert_eq!(
        calls
            .admit(&Sample::call(1), 2, Sample::user("@jan:b"), "D", now)
            .err(),
        Some(Refusal::NotInvited)
    );
}

#[test]
fn the_box_hosts_at_most_max_calls() {
    let mut calls = Sample::book("b");
    let now = Sample::now();
    for n in 0..u8::try_from(Limits::calls()).unwrap() {
        calls
            .create(
                Sample::call(n),
                Sample::user("@m:b"),
                &Sample::room(n),
                BTreeSet::new(),
                true,
                now,
            )
            .unwrap();
    }
    assert_eq!(
        calls.create(
            Sample::call(200),
            Sample::user("@m:b"),
            &Sample::room(200),
            BTreeSet::new(),
            true,
            now
        ),
        Err(Refusal::TooManyCalls)
    );
}
