//! What the log says of each step ([`Step::said`]), which a VM test reads.

use crate::Step;
use alloc::vec;

#[test]
fn a_join_and_a_move_say_where_and_as_what() {
    let join = Step::Join {
        managers: vec!["10.0.0.1:2377".into(), "10.0.0.2:2377".into()],
        token: "SWMTKN-m".into(),
        as_manager: true,
    };
    assert_eq!(
        join.said(2, "10.0.0.3"),
        "joined the Swarm at 10.0.0.1:2377,10.0.0.2:2377 as a manager"
    );
    let moved = Step::Move {
        managers: vec!["10.0.0.1:2377".into()],
        token: "SWMTKN-w".into(),
        as_manager: false,
    };
    assert_eq!(
        moved.said(2, "10.0.0.3"),
        "left its own Swarm and joined the Swarm at 10.0.0.1:2377 as a worker"
    );
}

#[test]
fn the_other_steps_say_what_the_box_waits_for_or_did() {
    assert_eq!(Step::Stay.said(2, "x"), "in the Swarm (2 boxes heard)");
    let wait = Step::Wait {
        starter: "alpha".into(),
    };
    assert_eq!(wait.said(1, "x"), "waiting for alpha to start the Swarm");
    assert_eq!(
        Step::Init.said(0, "10.0.0.3"),
        "started a Swarm, advertising 10.0.0.3"
    );
}
