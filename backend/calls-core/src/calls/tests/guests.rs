//! Guests on a link.

use std::vec;

use super::*;

#[test]
fn a_guest_comes_in_on_a_live_link_one_at_a_time() {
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
        .admit(&Sample::call(1), 1, Sample::user("@m:b"), "D", t0)
        .unwrap();
    // Only a member of the call makes a link, as who they are.
    assert_eq!(
        calls.invite(
            &Sample::call(1),
            1,
            &Sample::user("@eva:b"),
            "i1".into(),
            t0
        ),
        Err(Refusal::NotMember)
    );
    calls
        .invite(&Sample::call(1), 1, &Sample::user("@m:b"), "i1".into(), t0)
        .unwrap();

    assert_eq!(
        calls
            .admit_guest(&Sample::call(1), 2, "nope", "Ana", t0)
            .err(),
        Some(Refusal::NotInvited)
    );
    for bad in ["", "   ", "a\nb", &"x".repeat(41)] {
        assert_eq!(
            calls.admit_guest(&Sample::call(1), 2, "i1", bad, t0).err(),
            Some(Refusal::BadName),
            "{bad:?}"
        );
    }
    let call = calls
        .admit_guest(&Sample::call(1), 2, "i1", " Ana ", t0)
        .unwrap();
    let ana = &call.members()[&2];
    assert_eq!(ana.guest().as_ref().map(|g| g.name().as_str()), Some("Ana"));
    assert_eq!(ana.user().server(), "guest.invalid");
    // One guest per link at a time; back in once they left.
    assert_eq!(
        calls
            .admit_guest(&Sample::call(1), 3, "i1", "Bob", t0)
            .err(),
        Some(Refusal::InviteInUse)
    );
    calls.leave(2, t0);
    calls
        .admit_guest(&Sample::call(1), 3, "i1", "Ana", t0)
        .unwrap();

    // A guest makes no links and streams nothing.
    assert_eq!(
        calls.invite(
            &Sample::call(1),
            3,
            &Sample::user("@guest-3:guest.invalid"),
            "i2".into(),
            t0
        ),
        Err(Refusal::GuestsCannot)
    );
    assert_eq!(
        calls.go_live(&Sample::call(1), 3, &Sample::user("@guest-3:guest.invalid")),
        Err(Refusal::GuestsCannot)
    );

    // With the room's people gone the guest is stranded, and the link
    // lets nobody else in.
    assert_eq!(calls.stranded_guests(&Sample::call(1)), [] as [u64; 0]);
    assert!(calls.has_people(&Sample::call(1)));
    calls.leave(1, t0);
    assert_eq!(calls.stranded_guests(&Sample::call(1)), vec![3]);
    assert!(!calls.has_people(&Sample::call(1)));
    calls.leave(3, t0);
    assert_eq!(
        calls
            .admit_guest(&Sample::call(1), 4, "i1", "Ana", t0)
            .err(),
        Some(Refusal::NoSuchCall)
    );
}

#[test]
fn guest_links_expire_and_are_capped() {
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
        .admit(&Sample::call(1), 1, Sample::user("@m:b"), "D", t0)
        .unwrap();
    for n in 0..Limits::invites() {
        calls
            .invite(
                &Sample::call(1),
                1,
                &Sample::user("@m:b"),
                format!("i{n}"),
                t0,
            )
            .unwrap();
    }
    assert_eq!(
        calls.invite(
            &Sample::call(1),
            1,
            &Sample::user("@m:b"),
            "more".into(),
            t0
        ),
        Err(Refusal::TooManyInvites)
    );
    let later = t0 + Limits::invite_lasts() + Duration::from_secs(1);
    assert_eq!(
        calls
            .admit_guest(&Sample::call(1), 2, "i0", "Ana", later)
            .err(),
        Some(Refusal::NotInvited)
    );
    // Expired links make room for new ones.
    calls
        .invite(
            &Sample::call(1),
            1,
            &Sample::user("@m:b"),
            "fresh".into(),
            later,
        )
        .unwrap();
    calls
        .admit_guest(&Sample::call(1), 2, "fresh", "Ana", later)
        .unwrap();
}
