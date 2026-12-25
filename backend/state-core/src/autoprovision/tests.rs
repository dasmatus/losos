use super::*;

mod sync;

#[test]
fn box_names_are_path_safe() {
    for good in [
        "box",
        "mattbox",
        "box-001",
        "abc-123",
        "a",
        "0123456789abcdef0123456789abcdef",
    ] {
        assert!(BoxName::check(good).is_ok(), "{good}");
    }
    for bad in [
        "",
        "Box",
        "box/1",
        "box 2",
        "mayıldırım",
        // 33 characters, one past the boundary.
        "0123456789abcdefghijklmnopqrstuvwxyz9",
        "box..local",
        "-",
    ] {
        assert!(BoxName::check(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_default_name_comes_from_the_machine_id() {
    assert_eq!(
        BoxName::from_machine_id("c9409e2e6daces-off"),
        "box-c9409e2e"
    );
    // 0 or <8 hex leaves no distinctive suffix to read.
    assert_eq!(BoxName::from_machine_id(""), "mesh-box");
    assert_eq!(BoxName::from_machine_id("zzzz"), "mesh-box");
}

#[test]
fn ls_remote_heads_parse_and_branch_names_strip() {
    let out = "\
abcdefabcdefabcdefabcdefabcdefabcdefabcd\trefs/heads/provision
1234561234561234561234561234561234561234\trefs/heads/boxes/one
short\trefs/heads/bogus
deadbeefdeadbeefdeadbeefdeadbeefdeadbeef\tnot-a-head-ref
garbage without tabs
";
    let heads = RemoteHeads::parse(out);
    assert_eq!(
        heads.get("provision").map(String::as_str),
        Some("abcdefabcdefabcdefabcdefabcdefabcdefabcd")
    );
    assert_eq!(
        heads.get("boxes/one").map(String::as_str),
        Some("1234561234561234561234561234561234561234")
    );
    // Bad lines leave nothing, instead of keeping half a name.
    assert!(!heads.contains_key("bogus"));
    assert!(!heads.contains_key("not-a-head-ref"));
    assert_eq!(heads.len(), 2);
}

#[test]
fn a_provision_needs_the_shared_config_and_a_legal_name() {
    assert_eq!(Stage::plan(Some("{ ... }: {}"), "box-1"), Stage::StageIn);
    // No overrides, empty overrides or a bad name — anything stops
    // before destructive work.
    assert_eq!(Stage::plan(None, "box-1"), Stage::Refuse);
    assert_eq!(Stage::plan(Some("   \n"), "box-1"), Stage::Refuse);
    assert_eq!(Stage::plan(Some("{ ... }: {}"), "Box/1"), Stage::Refuse);
}

#[test]
fn the_take_message_names_the_gates() {
    let (s, b) = MeshPlan::take_message();
    assert!(s.starts_with("autoprovision: took"));
    assert!(b.contains("Apply gates"));
}

#[test]
fn the_mesh_reads_the_environment() {
    assert!(Mesh::mesh_from(None, None).is_none());
    assert_eq!(
        Mesh::keys_from(Some(" ed25519:a, ed25519:b\ned25519:c ")),
        ["ed25519:a", "ed25519:b", "ed25519:c"]
    );
    assert_eq!(Mesh::keys_from(None), [] as [String; 0]);
    assert!(Mesh::mesh_from(Some("   "), None).is_none());
    let m = Mesh::mesh_from(Some("  /run/h/control.sock "), None).expect("a socket in a var");
    assert_eq!(*m.control(), "/run/h/control.sock");
    assert_eq!(*m.box_name(), "mesh-box");
    assert_eq!(
        *Mesh::mesh_from(Some("/run/h/control.sock"), Some(" mattbox "))
            .expect("a mirror and a name")
            .box_name(),
        "mattbox"
    );
}
