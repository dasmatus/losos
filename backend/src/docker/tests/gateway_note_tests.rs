use crate::docker::GatewayNote;
use crate::edge::EdgeStatus;
use crate::fake::FakeLosos;

#[test]
fn a_gateway_is_noted_and_stays_noted() {
    let dir = tempfile::tempdir().expect("dir");
    let file = dir.path().join("swarm-gateway.env");
    let says = || std::fs::read_to_string(&file).expect("a note");
    let mut note = GatewayNote::at(Some(file.clone()));

    // Nothing in reach is an answer too: the boxes make their own Swarm.
    let alone = EdgeStatus::found(Vec::new(), true, None);
    note.keep(&alone);
    assert_eq!(says(), "LOSOS_SWARM_GATEWAY_URL=\n");

    // An official edge is not of this network.
    note.keep(FakeLosos::new().edge());
    assert_eq!(says(), "LOSOS_SWARM_GATEWAY_URL=\n");

    let fake = FakeLosos::new().with_local_gateway();
    note.keep(fake.edge());
    let noted = format!("LOSOS_SWARM_GATEWAY_URL={}\n", fake.edge().edges()[0].url());
    assert_eq!(says(), noted);
    note.keep(&alone);
    assert_eq!(says(), noted, "a gateway that restarts is not forgotten");
}
