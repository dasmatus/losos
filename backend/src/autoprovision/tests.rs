use super::*;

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
        assert!(check_box_name(good).is_ok(), "{good}");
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
        assert!(check_box_name(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_default_name_comes_from_the_machine_id() {
    assert_eq!(default_box_name("c9409e2e6daces-off"), "box-c9409e2e");
    // 0 or <8 hex leaves no distinctive suffix to read.
    assert_eq!(default_box_name(""), "mesh-box");
    assert_eq!(default_box_name("zzzz"), "mesh-box");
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
    let heads = remote_heads(out);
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
    assert_eq!(plan_provision(Some("{ ... }: {}"), "box-1"), Stage::StageIn);
    // No overrides, empty overrides or a bad name — anything stops
    // before destructive work.
    assert_eq!(plan_provision(None, "box-1"), Stage::Refuse);
    assert_eq!(plan_provision(Some("   \n"), "box-1"), Stage::Refuse);
    assert_eq!(plan_provision(Some("{ ... }: {}"), "Box/1"), Stage::Refuse);
}

fn mark(sha: &str, text: &str) -> Mark {
    Mark {
        sha: sha.to_string(),
        text: text.to_string(),
        pushed_at: None,
        at: None,
    }
}

#[test]
fn no_mark_yields_to_the_mirror() {
    // Provisioned boxes start with the mesh's text as their own.
    assert_eq!(
        plan_mesh("mesh's text", Some(("mesh's text", "h1", 10)), None),
        MeshPlan::Nothing
    );
    assert_eq!(
        plan_mesh("this box's text", Some(("mesh's text", "h1", 10)), None),
        MeshPlan::Take
    );
    // A brand-new mirror has nothing to take; this box seeds it.
    assert_eq!(plan_mesh("anything", None, None), MeshPlan::Push);
}

#[test]
fn only_one_side_moving_creates_no_conflict() {
    let m = mark("h1", "the shared text");
    // Same on both sides.
    assert_eq!(
        plan_mesh(
            "the shared text",
            Some(("the shared text", "h1", 5)),
            Some(&m)
        ),
        MeshPlan::Nothing
    );
    // The mirror moved; the box did not. Take it.
    assert_eq!(
        plan_mesh("the shared text", Some(("newer text", "h2", 9)), Some(&m)),
        MeshPlan::Take
    );
    // The box moved; the mirror did not. Push.
    assert_eq!(
        plan_mesh("a newer edit", Some(("the shared text", "h1", 5)), Some(&m)),
        MeshPlan::Push
    );
    // A mirror with no branch gets seeded, even with a mark.
    assert_eq!(plan_mesh("a newer edit", None, Some(&m)), MeshPlan::Push);
}

#[test]
fn both_moving_resolves_by_the_last_writer() {
    // The box pushed at 10; the mirror's head says 7 is a take at h2.
    let m = Mark {
        pushed_at: Some(10),
        ..mark("h1", "the shared text")
    };
    assert_eq!(
        plan_mesh("box's text", Some(("older mesh text", "h2", 7)), Some(&m)),
        MeshPlan::Push
    );
    // The mirror head is newer: it wins.
    assert_eq!(
        plan_mesh("box's text", Some(("newer mesh text", "h2", 11)), Some(&m)),
        MeshPlan::Take
    );
    // Same instant: a counted push of the box's own wins the tie, since
    // the mirror head already agrees with *something* of this box's.
    assert_eq!(
        plan_mesh("box's text", Some(("mesh text", "h2", 10)), Some(&m)),
        MeshPlan::Push
    );
    // A box that has never pushed loses to any mirror movement, however
    // old: there is no moment of its own to win with.
    let unpushed = mark("h1", "the shared text");
    assert_eq!(
        plan_mesh("box's text", Some(("mesh text", "h2", 1)), Some(&unpushed)),
        MeshPlan::Take
    );
}

#[test]
fn push_and_take_messages_name_the_winner() {
    let (s, b) = mesh_push_message("mattbox", "c0ffee", 1_690_000_000);
    assert_eq!(s, "autoprovision: mattbox pushed this box's configuration");
    assert!(b.contains("Sync: mattbox c0ffee 1690000000"));
    assert!(b.contains("c0ffee"));
    let (s, b) = mesh_take_message();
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
    assert!(Mesh::keys_from(None).is_empty());
    assert!(Mesh::mesh_from(Some("   "), None).is_none());
    let m = Mesh::mesh_from(Some("  /srv/mirror.git "), None).expect("a mirror in a var");
    assert_eq!(m.url, "/srv/mirror.git");
    assert_eq!(m.box_name, "mesh-box");
    assert_eq!(
        Mesh::mesh_from(Some("/srv/mirror.git"), Some(" mattbox "))
            .expect("a mirror and a name")
            .box_name,
        "mattbox"
    );
}
