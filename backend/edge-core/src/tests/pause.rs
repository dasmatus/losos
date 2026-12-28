//! When a sharing box pauses, resumes and forgets.

use crate::{OutageClock, RebuildNow, SharingNow, SharingStep};

fn sharing(on: bool, paused: bool) -> SharingNow {
    SharingNow::build()
        .on(on)
        .paused(paused)
        .edge_seen(true)
        .rebuild(RebuildNow::Idle)
        .done()
}

fn clock(reachable: bool, since: u64) -> OutageClock {
    let mut c = OutageClock::default();
    c.observe(reachable, since);
    c
}

#[test]
fn sharing_pauses_only_after_the_whole_wait() {
    let down = clock(false, 100);
    assert_eq!(
        down.step(sharing(true, false), 699, 600),
        SharingStep::Nothing
    );
    assert_eq!(
        down.step(sharing(true, false), 700, 600),
        SharingStep::Pause
    );
    // 0 is never.
    assert_eq!(
        down.step(sharing(true, false), 99_999, 0),
        SharingStep::Nothing
    );
}

#[test]
fn one_answer_restarts_the_wait() {
    let mut c = clock(false, 0);
    c.observe(true, 500);
    c.observe(false, 520);
    assert_eq!(c.step(sharing(true, false), 700, 600), SharingStep::Nothing);
    assert_eq!(c.step(sharing(true, false), 1120, 600), SharingStep::Pause);
}

#[test]
fn a_paused_box_resumes_after_a_minute_of_answers() {
    let up = clock(true, 1000);
    assert_eq!(
        up.step(sharing(false, true), 1059, 600),
        SharingStep::Nothing
    );
    assert_eq!(
        up.step(sharing(false, true), 1060, 600),
        SharingStep::Resume
    );
    let down = clock(false, 1000);
    assert_eq!(
        down.step(sharing(false, true), 9000, 600),
        SharingStep::Nothing
    );
}

#[test]
fn a_rebuild_in_flight_is_never_written_over() {
    let mut now = sharing(true, false);
    now.set_rebuild(RebuildNow::Running);
    assert_eq!(clock(false, 0).step(now, 10_000, 600), SharingStep::Nothing);
    let mut paused = sharing(false, true);
    paused.set_rebuild(RebuildNow::Running);
    assert_eq!(
        clock(true, 0).step(paused, 10_000, 600),
        SharingStep::Nothing
    );
}

#[test]
fn the_owners_switch_ends_a_pause_and_unseen_edges_never_start_one() {
    assert_eq!(
        clock(true, 0).step(sharing(true, true), 0, 600),
        SharingStep::Forget
    );
    let mut unseen = sharing(true, false);
    unseen.set_edge_seen(false);
    assert_eq!(
        clock(false, 0).step(unseen, 10_000, 600),
        SharingStep::Nothing
    );
    assert_eq!(clock(true, 0).step(unseen, 0, 600), SharingStep::SeenEdge);
    // Sharing off and never paused: the owner's choice, left alone.
    assert_eq!(
        clock(true, 0).step(sharing(false, false), 10_000, 600),
        SharingStep::Nothing
    );
}
