//! Who gets into a call.

use super::*;

#[test]
fn only_invited_people_get_in() {
    let mut calls = Sample::book("b");
    let now = Sample::now();
    calls
        .create(
            Sample::call(1),
            Sample::user("@m:b"),
            Sample::home(),
            Sample::people(&["@eva:b"]),
            true,
            now,
        )
        .unwrap();
    // The creator is invited without listing themself.
    assert!(calls
        .admit(&Sample::call(1), 1, Sample::user("@m:b"), "DEV1", now)
        .is_ok());
    assert!(calls
        .admit(&Sample::call(1), 2, Sample::user("@eva:b"), "DEV2", now)
        .is_ok());
    assert_eq!(
        calls
            .admit(&Sample::call(1), 3, Sample::user("@mallory:b"), "DEV3", now)
            .err(),
        Some(Refusal::NotInvited)
    );
    assert_eq!(
        calls
            .admit(&Sample::call(2), 3, Sample::user("@eva:b"), "DEV3", now)
            .err(),
        Some(Refusal::NoSuchCall)
    );
    assert_eq!(
        calls
            .admit(
                &Sample::call(1),
                3,
                Sample::user("@eva:b"),
                "bad device!",
                now
            )
            .err(),
        Some(Refusal::BadDevice)
    );
    assert_eq!(calls.get(&Sample::call(1)).unwrap().members().len(), 2);
}

#[test]
fn a_call_holds_at_most_max_members() {
    let mut calls = Sample::book("b");
    let now = Sample::now();
    calls
        .create(
            Sample::call(1),
            Sample::user("@m:b"),
            Sample::home(),
            BTreeSet::new(),
            true,
            now,
        )
        .unwrap();
    for pid in 0..Limits::members() as u64 {
        calls
            .admit(&Sample::call(1), pid, Sample::user("@m:b"), "D", now)
            .unwrap();
    }
    assert_eq!(
        calls
            .admit(&Sample::call(1), 99, Sample::user("@m:b"), "D", now)
            .err(),
        Some(Refusal::Full)
    );
}

#[test]
fn call_of_finds_a_members_call() {
    let mut calls = Sample::book("b");
    let now = Sample::now();
    calls
        .create(
            Sample::call(1),
            Sample::user("@m:b"),
            Sample::home(),
            BTreeSet::new(),
            false,
            now,
        )
        .unwrap();
    calls
        .admit(&Sample::call(1), 4, Sample::user("@m:b"), "D", now)
        .unwrap();
    assert_eq!(
        calls.call_of(4).map(|(id, _)| id.clone()),
        Some(Sample::call(1))
    );
    assert!(calls.call_of(5).is_none());
}
