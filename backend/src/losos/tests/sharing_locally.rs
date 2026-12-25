use super::*;

// ── Sharing with the local edge gateways (kindashared) ───────────────────

fn locally_body(fake: &FakeLosos, on: bool) -> String {
    Patch::new("sharingLocally", on)
        .into_lines(fake.config())
        .join("\n")
}

fn local_line(fake: &FakeLosos) -> bool {
    Overrides::new(&fake.config().join("\n"))
        .settings()
        .sharing_locally()
        .on()
}

#[test]
fn sharing_locally_is_refused_through_an_official_edge_alone() {
    // The default fake's edge is official and tertiary: any edge, but
    // not a local edge gateway.
    let mut fake = FakeLosos::new();
    let before = fake.config().clone();
    let body = locally_body(&fake, true);
    let err = cmd_apply(&mut fake, &body).unwrap_err();
    assert!(
        err.downcast_ref::<crate::edge::LocalGatewayRequired>()
            .is_some(),
        "{err:?}"
    );
    assert_eq!(*fake.config(), before, "overrides.nix must be untouched");
    assert!(!fake.spawned());

    let mut fake = FakeLosos::new().with_local_gateway();
    let body = locally_body(&fake, true);
    cmd_apply(&mut fake, &body).unwrap();
    assert!(local_line(&fake));
    assert!(fake.state().edge_seen().local());
    // Sharing through the official edges is a separate switch, untouched.
    assert_eq!(fake.state().mode(), Mode::Local);
}

#[test]
fn no_local_gateway_pauses_local_sharing_and_one_brings_it_back() {
    use crate::edge::{OutageClock, SharingStep};
    let mut fake = FakeLosos::new().with_local_gateway();
    fake.state_mut().set_claimed(true);
    let body = locally_body(&fake, true);
    cmd_apply(&mut fake, &body).unwrap();
    fake.state_mut()
        .rebuild_mut()
        .as_mut()
        .unwrap()
        .set_state(RebuildState::Done);
    fake.set_spawned(false);
    let mesh_before = sharing_line(&fake);

    let mut clock = OutageClock::default();
    clock.observe(false, 1000);
    clock.observe(false, 1599);
    assert_eq!(
        local_sharing_tick(&mut fake, &clock, 1599, 600).unwrap(),
        SharingStep::Nothing
    );
    clock.observe(false, 1600);
    assert_eq!(
        local_sharing_tick(&mut fake, &clock, 1600, 600).unwrap(),
        SharingStep::Pause
    );
    assert!(!local_line(&fake));
    assert_eq!(fake.state().local_sharing_paused_at(), Some(1600));
    assert_eq!(
        sharing_line(&fake),
        mesh_before,
        "the pause leaves sharing through the mesh alone"
    );
    assert!(fake.spawned());
    assert_eq!(
        cmd_edge(&mut fake).unwrap()["localSharingPausedAt"],
        json!(1600)
    );

    fake.state_mut()
        .rebuild_mut()
        .as_mut()
        .unwrap()
        .set_state(RebuildState::Done);
    clock.observe(true, 2000);
    clock.observe(true, 2060);
    assert_eq!(
        local_sharing_tick(&mut fake, &clock, 2060, 600).unwrap(),
        SharingStep::Resume
    );
    assert!(local_line(&fake));
    assert_eq!(fake.state().local_sharing_paused_at(), None);
}

#[test]
fn edge_status_says_when_sharing_was_paused() {
    let mut fake = FakeLosos::new();
    assert_eq!(cmd_edge(&mut fake).unwrap()["sharingPausedAt"], Value::Null);
    fake.state_mut().set_sharing_paused_at(Some(42));
    assert_eq!(cmd_edge(&mut fake).unwrap()["sharingPausedAt"], json!(42));
}

#[test]
fn edge_status_says_whether_the_edge_can_read_the_traffic() {
    let mut fake = FakeLosos::new();
    assert_eq!(
        cmd_edge(&mut fake).unwrap()["publicTls"],
        json!({ "own": null, "checkedAt": null, "seen": {} })
    );
    fake.set_public_tls(crate::edge::PublicTls::from_files(
        Some("box.losos.cfd\n"),
        Some(r#"{"checkedAt":"2026-10-28T21:00:00Z","names":{"box.losos.cfd":"ok"}}"#),
    ));
    assert_eq!(
        cmd_edge(&mut fake).unwrap()["publicTls"],
        json!({
            "own": ["box.losos.cfd"],
            "checkedAt": "2026-10-28T21:00:00Z",
            "seen": { "box.losos.cfd": "ok" },
        })
    );
}
