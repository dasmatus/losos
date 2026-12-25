use super::*;

#[test]
fn going_local_never_asks_about_the_edge() {
    let mut fake = FakeLosos::new().without_edge();
    fake.state_mut().set_mode(Mode::Mesh);
    fake.state_mut().set_sharing(true);
    cmd_change(&mut fake, Mode::Local).unwrap();
    assert_eq!(fake.state().mode(), Mode::Local);
    assert!(fake.spawned());
    assert_eq!(fake.edge_asked(), 0);
}

#[test]
fn an_apply_that_joins_the_mesh_needs_no_edge() {
    let mut fake = FakeLosos::new().without_edge();
    let body = Overrides::shipped()
        .replace(
            "losos.cluster.enable = false;",
            "losos.cluster.enable = true;",
        )
        .replace(
            "losos.hostName = \"losos\";",
            "losos.hostName = \"kitchen\";",
        );
    fake.set_config(
        body.replace(
            "losos.cluster.enable = true;",
            "losos.cluster.enable = false;",
        )
        .lines()
        .map(str::to_string)
        .collect(),
    );
    let out = cmd_apply(&mut fake, &body).unwrap();
    assert!(out["job"].is_string());
    assert!(fake.spawned());
}

#[test]
fn joining_the_mesh_needs_a_name_of_its_own_before_the_rebuild() {
    let mut fake = FakeLosos::new();
    let join = Overrides::shipped().replace(
        "losos.cluster.enable = false;",
        "losos.cluster.enable = true;",
    );
    let err = cmd_apply(&mut fake, &join).unwrap_err();
    assert_eq!(
        err.downcast_ref::<crate::edge::MeshNotReady>(),
        Some(&crate::edge::MeshNotReady::StockName)
    );
    assert!(!fake.spawned());
    let named = join.replace(
        "losos.hostName = \"losos\";",
        "losos.hostName = \"kitchen\";",
    );
    assert!(cmd_apply(&mut fake, &named).unwrap()["job"].is_string());
    assert!(fake.spawned());
}

#[test]
fn an_apply_that_leaves_sharing_on_passes_while_the_edge_is_away() {
    // The default body has sharingMyStorage = false already: a hostname
    // change during an edge outage is not a sharing decision.
    let mut fake = FakeLosos::new().without_edge();
    let body = Overrides::shipped().replace(
        "losos.hostName = \"losos\";",
        "losos.hostName = \"salmon\";",
    );
    let out = cmd_apply(&mut fake, &body).unwrap();
    assert!(out["job"].is_string());
    assert!(fake.spawned());
    assert_eq!(cmd_settings(&mut fake).unwrap()["hostName"], "salmon");
}

#[test]
fn with_an_edge_in_reach_mesh_mode_goes_through_as_before() {
    let mut fake = FakeLosos::new();
    cmd_change(&mut fake, Mode::Mesh).unwrap();
    assert_eq!(fake.state().mode(), Mode::Mesh);
    assert!(fake.spawned());
}
