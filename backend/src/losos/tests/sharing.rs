use super::*;

// ── The edge gate (crate::edge) ─────────────────────────────────────

#[test]
fn mesh_mode_is_refused_with_no_edge_in_reach_and_nothing_is_written() {
    let mut fake = FakeLosos::new().without_edge();
    let before = fake.config().clone();
    let err = cmd_change(&mut fake, Mode::Mesh).unwrap_err();
    let why = err
        .downcast_ref::<crate::edge::EdgeRequired>()
        .expect("the refusal is typed, so the HTTP layer can map it to a 409");
    assert_eq!(why.setting(), "losos.sharingMyStorage");
    assert_eq!(*fake.config(), before, "overrides.nix must be untouched");
    assert_eq!(fake.state().mode(), Mode::Local);
    assert!(!fake.spawned(), "no rebuild may start for a refused change");
    assert_eq!(fake.edge_asked(), 1);
}

#[test]
fn an_outage_pauses_sharing_once_and_an_edge_brings_it_back() {
    use crate::edge::{OutageClock, SharingStep};
    let mut fake = sharing_fake();
    assert!(
        fake.state().edge_seen().sharing(),
        "the gate passed, so an edge answered"
    );
    let mut clock = OutageClock::default();

    clock.observe(false, 1000);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 1000, 600).unwrap(),
        SharingStep::Nothing
    );
    clock.observe(false, 1599);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 1599, 600).unwrap(),
        SharingStep::Nothing
    );
    assert!(sharing_line(&fake) && !fake.spawned());

    clock.observe(false, 1600);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 1600, 600).unwrap(),
        SharingStep::Pause
    );
    assert!(!sharing_line(&fake), "overrides.nix says sharing is off");
    assert_eq!(fake.state().mode(), Mode::Local);
    assert_eq!(fake.state().sharing_paused_at(), Some(1600));
    assert!(
        fake.spawned(),
        "the pause is a rebuild like the owner's switch"
    );

    // Nothing more while the rebuild runs, or while the edge stays away.
    fake.set_spawned(false);
    clock.observe(false, 2000);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 2000, 600).unwrap(),
        SharingStep::Nothing
    );
    fake.state_mut()
        .rebuild_mut()
        .as_mut()
        .unwrap()
        .set_state(RebuildState::Done);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 2000, 600).unwrap(),
        SharingStep::Nothing
    );
    assert!(!fake.spawned());

    // The edge answers; a minute later sharing is back.
    clock.observe(true, 2020);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 2020, 600).unwrap(),
        SharingStep::Nothing
    );
    clock.observe(true, 2080);
    assert_eq!(
        sharing_tick(&mut fake, &clock, 2080, 600).unwrap(),
        SharingStep::Resume
    );
    assert!(sharing_line(&fake));
    assert_eq!(fake.state().mode(), Mode::Mesh);
    assert_eq!(fake.state().sharing_paused_at(), None);
    assert!(fake.state().edge_seen().sharing());
    assert!(fake.spawned());
}
