use super::*;

#[test]
fn the_owner_going_local_during_a_pause_is_not_undone() {
    use crate::edge::{OutageClock, SharingStep};
    let mut fake = sharing_fake();
    let mut clock = OutageClock::default();
    clock.observe(false, 0);
    clock.observe(false, 600);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 600, 600).unwrap(),
        SharingStep::Pause
    );
    fake.state_mut()
        .rebuild_mut()
        .as_mut()
        .unwrap()
        .set_state(RebuildState::Done);

    cmd_change(&mut fake, Mode::Local).unwrap();
    fake.state_mut()
        .rebuild_mut()
        .as_mut()
        .unwrap()
        .set_state(RebuildState::Done);
    assert_eq!(fake.state().sharing_paused_at(), None);
    clock.observe(true, 700);
    clock.observe(true, 800);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 800, 600).unwrap(),
        SharingStep::Nothing
    );
    assert!(!sharing_line(&fake));
}

#[test]
fn a_box_that_never_reached_an_edge_is_never_paused() {
    use crate::edge::{OutageClock, SharingStep};
    // Sharing set in the configuration with no edge anywhere, the way
    // the shared side's VM tests boot.
    let mut fake = FakeLosos::new().without_edge();
    fake.state_mut().set_claimed(true);
    fake.set_config(Patch::sharing_my_storage(true).into_lines(fake.config()));
    let mut clock = OutageClock::default();
    clock.observe(false, 0);
    clock.observe(false, 10_000);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 10_000, 600).unwrap(),
        SharingStep::Nothing
    );
    assert!(sharing_line(&fake) && !fake.spawned());
}

#[test]
fn an_unclaimed_box_that_sees_an_edge_writes_no_state() {
    use crate::edge::{OutageClock, SharingStep};
    // A fresh box whose overrides turn sharing on (the factory default
    // is off), no state file yet. A state file is what marks a box
    // claimed, so writing one here would shut the claim route on its
    // owner.
    let mut fake = FakeLosos::new();
    fake.set_config(Patch::new("sharingMyStorage", true).into_lines(fake.config()));
    assert!(!fake.state().claimed() && sharing_line(&fake));
    let mut clock = OutageClock::default();
    clock.observe(true, 100);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 100, 600).unwrap(),
        SharingStep::Nothing
    );
    assert_eq!(*fake.state(), State::default(), "nothing was saved");
}
