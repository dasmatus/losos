use crate::docker::hive::Unfinished;
use crate::docker::{Offer, Step, Swarm};

/// Docker's own word for where the engine stands.
struct Word;

impl Word {
    fn of(word: &str) -> Swarm {
        Swarm::Other {
            word: losos_states::State::read(word),
        }
    }
}

#[test]
fn a_failed_join_is_given_up_after_three_minutes() {
    let join = Unfinished::default();
    join.join_failed();
    assert!(!join.is_overdue(&Word::of("pending"), 900));
    assert!(!join.is_overdue(&Word::of("error"), 1000));
    assert!(!join.is_overdue(&Word::of("error"), 1179));
    assert!(join.is_overdue(&Word::of("error"), 1180));
}

#[test]
fn a_daemon_that_tries_again_gets_its_three_minutes_afresh() {
    let join = Unfinished::default();
    join.join_failed();
    assert!(!join.is_overdue(&Word::of("error"), 1000));
    assert!(!join.is_overdue(&Word::of("pending"), 1100));
    assert!(!join.is_overdue(&Word::of("error"), 1200));
    assert!(join.is_overdue(&Word::of("error"), 1380));
}

#[test]
fn a_box_that_was_in_its_swarm_is_never_made_to_leave_it() {
    let join = Unfinished::default();
    assert!(!join.is_overdue(&Word::of("error"), 1000));
    assert!(!join.is_overdue(&Word::of("error"), 9000));
    join.join_failed();
    let inside = Swarm::Worker {
        cluster: "c1".into(),
    };
    assert!(!join.is_overdue(&inside, 9100));
    assert!(!join.is_overdue(&Word::of("error"), 9200));
    assert!(!join.is_overdue(&Word::of("error"), 19000));
}

#[test]
fn a_box_joins_again_only_while_a_swarm_is_offered() {
    let mine = Offer::default();
    assert_eq!(Offer::rejoin("beta", &mine, &[]), Step::Stay);
    let offer = Offer {
        cluster: Some("c1".into()),
        managers: vec!["192.168.1.2:2377".into()],
        manager_token: Some("SWMTKN-m".into()),
        manager_count: 1,
        ..Offer::default()
    };
    let step = Offer::rejoin("beta", &mine, &[("alpha".into(), offer)]);
    let again = Step::Move {
        managers: vec!["192.168.1.2:2377".into()],
        token: "SWMTKN-m".into(),
        as_manager: true,
    };
    assert_eq!(step, again);
}
