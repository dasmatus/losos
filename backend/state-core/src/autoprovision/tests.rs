use super::*;
use alloc::string::String;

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
