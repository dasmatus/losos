use super::*;
use crate::losos::local_sharing::LocalSharing;

// ── Sharing with the box's own network (kindashared) ─────────────────────

fn locally_body(fake: &FakeLosos, on: bool) -> String {
    Patch::new("sharingLocally", on)
        .into_lines(fake.config())
        .join("\n")
}

fn name_box(fake: &mut FakeLosos, name: &str) {
    let mut lines: Vec<String> = fake.config().clone();
    lines.retain(|line| !line.contains("losos.hostName"));
    lines.insert(lines.len() - 1, format!("  losos.hostName = \"{name}\";"));
    fake.set_config(lines);
}

fn local_line(fake: &FakeLosos) -> bool {
    Overrides::new(&fake.config().join("\n"))
        .settings()
        .sharing_locally()
        .on()
}

#[test]
fn sharing_locally_needs_no_edge_and_a_name() {
    let mut fake = FakeLosos::new();
    fake.set_edge(crate::edge::EdgeStatus::found(Vec::new(), true, None));
    name_box(&mut fake, "kitchen");
    let body = locally_body(&fake, true);
    cmd_apply(&mut fake, &body).unwrap();
    assert!(local_line(&fake));
    // Sharing through the official edges is a separate switch, untouched.
    assert_eq!(fake.state().mode(), Mode::Local);

    let mut stock = FakeLosos::new();
    name_box(&mut stock, "losos");
    let body = locally_body(&stock, true);
    let err = cmd_apply(&mut stock, &body).unwrap_err();
    assert!(
        err.downcast_ref::<crate::edge::MeshNotReady>().is_some(),
        "{err:?}"
    );
    assert!(!stock.spawned());
}

#[test]
fn a_pause_of_an_older_build_ends_with_sharing_back_on() {
    let mut fake = FakeLosos::new();
    fake.state_mut().set_claimed(true);
    fake.set_config(Patch::new("sharingLocally", false).into_lines(fake.config()));
    assert!(!LocalSharing::resume(&mut fake).unwrap(), "never paused");
    fake.state_mut().set_local_sharing_paused_at(Some(1600));
    assert!(LocalSharing::resume(&mut fake).unwrap());
    assert!(local_line(&fake) && fake.spawned());
    assert_eq!(fake.state().local_sharing_paused_at(), None);
    assert!(!LocalSharing::resume(&mut fake).unwrap(), "once");
}

#[test]
fn edge_status_says_when_sharing_was_paused() {
    let mut fake = FakeLosos::new();
    assert_eq!(
        EdgeLink::document(&mut fake).unwrap()["sharingPausedAt"],
        Value::Null
    );
    fake.state_mut().set_sharing_paused_at(Some(42));
    assert_eq!(
        EdgeLink::document(&mut fake).unwrap()["sharingPausedAt"],
        json!(42)
    );
}

#[test]
fn edge_status_says_whether_the_edge_can_read_the_traffic() {
    let mut fake = FakeLosos::new();
    assert_eq!(
        EdgeLink::document(&mut fake).unwrap()["publicTls"],
        json!({ "own": null, "checkedAt": null, "seen": {} })
    );
    fake.set_public_tls(crate::edge::PublicTls::from_files(
        Some("box.losos.cfd\n"),
        Some(r#"{"checkedAt":"2026-10-28T21:00:00Z","names":{"box.losos.cfd":"ok"}}"#),
    ));
    assert_eq!(
        EdgeLink::document(&mut fake).unwrap()["publicTls"],
        json!({
            "own": ["box.losos.cfd"],
            "checkedAt": "2026-10-28T21:00:00Z",
            "seen": { "box.losos.cfd": "ok" },
        })
    );
}
