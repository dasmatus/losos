//! What an agent may do in a call, and who streams it.

use std::vec;

use super::*;

#[test]
fn an_agent_is_not_a_person_of_the_room() {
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
        .admit(&Sample::call(1), 1, Sample::user("@m:b"), "D", now)
        .unwrap();
    // The agent a person added speaks as that person, on the same device.
    calls
        .admit(&Sample::call(1), 2, Sample::user("@m:b"), "D", now)
        .unwrap();
    calls.mark_agent(&Sample::call(1), 2);
    assert!(calls.has_people(&Sample::call(1)));
    assert_eq!(calls.stranded_guests(&Sample::call(1)), [] as [u64; 0]);

    // An agent invites nobody and streams nothing.
    assert_eq!(
        calls.invite(
            &Sample::call(1),
            2,
            &Sample::user("@m:b"),
            "x".repeat(22),
            now
        ),
        Err(Refusal::GuestsCannot)
    );
    assert_eq!(
        calls.go_live(&Sample::call(1), 2, &Sample::user("@m:b")),
        Err(Refusal::GuestsCannot)
    );

    // Once the person is gone the agent is stranded, like a guest.
    calls.leave(1, now);
    assert!(!calls.has_people(&Sample::call(1)));
    assert_eq!(calls.stranded_guests(&Sample::call(1)), vec![2]);
}

#[test]
fn one_member_streams_a_call_at_a_time() {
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
    calls
        .admit(&Sample::call(1), 1, Sample::user("@m:b"), "D", now)
        .unwrap();
    calls
        .admit(&Sample::call(1), 2, Sample::user("@eva:b"), "D", now)
        .unwrap();

    // A participant is only who joined as it.
    assert_eq!(
        calls.go_live(&Sample::call(1), 1, &Sample::user("@eva:b")),
        Err(Refusal::NotMember)
    );
    assert_eq!(
        calls.go_live(&Sample::call(1), 9, &Sample::user("@m:b")),
        Err(Refusal::NotMember)
    );
    assert_eq!(
        calls.go_live(&Sample::call(2), 1, &Sample::user("@m:b")),
        Err(Refusal::NoSuchCall)
    );

    calls
        .go_live(&Sample::call(1), 1, &Sample::user("@m:b"))
        .unwrap();
    calls
        .go_live(&Sample::call(1), 1, &Sample::user("@m:b"))
        .unwrap();
    assert_eq!(
        calls.go_live(&Sample::call(1), 2, &Sample::user("@eva:b")),
        Err(Refusal::AlreadyLive)
    );
    assert!(!calls.end_live(&Sample::call(1), 2));
    assert!(calls.end_live(&Sample::call(1), 1));
    calls
        .go_live(&Sample::call(1), 2, &Sample::user("@eva:b"))
        .unwrap();

    // Leaving ends the member's stream.
    calls.leave(2, now);
    assert_eq!(*calls.get(&Sample::call(1)).unwrap().live(), None);
}

#[test]
fn a_stop_from_someone_else_leaves_the_stream_on() {
    let mut calls = Sample::book("b");
    let (call, eva, jan) = (
        Sample::call(1),
        Sample::user("@eva:b"),
        Sample::user("@jan:b"),
    );
    calls
        .create(
            call.clone(),
            eva.clone(),
            Sample::home(),
            Sample::people(&["@jan:b"]),
            true,
            Sample::now(),
        )
        .unwrap();
    for (pid, user) in [(1, &eva), (2, &jan)] {
        calls
            .admit(&call, pid, user.clone(), "D", Sample::now())
            .unwrap();
    }
    assert_eq!(calls.stream(&call, 1, &eva, true), Ok(()));
    assert_eq!(
        calls.stream(&call, 2, &jan, true),
        Err(Refusal::AlreadyLive)
    );
    assert_eq!(calls.stream(&call, 2, &jan, false), Ok(()));
    assert_eq!(*calls.get(&call).unwrap().live(), Some(1));
    assert_eq!(calls.stream(&call, 1, &eva, false), Ok(()));
    assert_eq!(*calls.get(&call).unwrap().live(), None);
    let gone = Sample::call(2);
    assert_eq!(calls.stream(&gone, 1, &eva, false), Ok(()));
}
