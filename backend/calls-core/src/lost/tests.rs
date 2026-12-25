use super::*;

/// A second of the test's clock.
struct At;

impl At {
    fn sec(n: u64) -> Duration {
        Duration::from_secs(n)
    }
}

#[test]
fn a_member_in_reach_is_looked_at_when_due() {
    let lost = Lost::default();
    let clock = || unreachable!("nobody is lost");
    assert_eq!(lost.next_look(At::sec(500), clock), Some(At::sec(500)));
}

#[test]
fn a_lost_member_is_kept_until_the_grace_ends() {
    let mut lost = Lost::default();
    lost.quiet(At::sec(100));
    let look = |due, now| lost.next_look(At::sec(due), || At::sec(now));
    assert_eq!(look(101, 100), Some(At::sec(101)));
    assert_eq!(look(200, 114), Some(At::sec(115)));
    assert_eq!(look(200, 115), None);
}

#[test]
fn a_second_silence_does_not_start_the_grace_over() {
    let mut lost = Lost::default();
    lost.quiet(At::sec(100));
    lost.quiet(At::sec(110));
    assert_eq!(lost.next_look(At::sec(200), || At::sec(115)), None);
}

#[test]
fn a_member_who_came_back_has_the_whole_grace_again() {
    let mut lost = Lost::default();
    lost.quiet(At::sec(100));
    lost.back();
    lost.quiet(At::sec(120));
    let look = lost.next_look(At::sec(200), || At::sec(130));
    assert_eq!(look, Some(At::sec(135)));
}
