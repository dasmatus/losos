use super::*;

#[test]
fn the_clone_is_the_channel_the_box_will_follow() {
    let acts = plan_install(&opts(), &targets()).unwrap().0;
    let clone = acts
        .iter()
        .find_map(|a| match a {
            Step::FetchConfig(Config::Clone { url, branch }, _) => {
                Some((url.as_str(), branch.as_deref()))
            }
            _ => None,
        })
        .expect("the plan clones the flake");
    assert_eq!(
        clone,
        (
            "https://github.com/dasmatus/losos.git",
            Some("channel/daily")
        )
    );
}

/// A provision lays the mesh's staged configuration into the clone
/// before disko formats, and records the box on the mirror only after
/// the tree is on the disk.
#[test]
fn a_provision_installs_the_mesh_config_and_registers_the_box_last() {
    let o = Options {
        provision_stage: Some(PathBuf::from("/run/losos-provision")),
        mirror: Some("https://mirror.example.org/mesh.git".into()),
        box_name: Some("box-1".into()),
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    let write_target = index_of(&acts, |a| matches!(a, Step::WriteFile(..)));
    let lay = index_of(&acts, |a| {
        matches!(a, Step::Custom(Extra::LayProvision(..)))
    });
    let disko = index_of(&acts, |a| matches!(a, Step::Format(Format::Flake(_), _)));
    let lay_flake = index_of(&acts, |a| matches!(a, Step::LayConfig(..)));
    let register = index_of(&acts, |a| {
        matches!(a, Step::Custom(Extra::RegisterProvision(..)))
    });

    assert!(acts
        .iter()
        .any(|a| matches!(a, Step::Custom(Extra::Log(t)) if t.contains("box-1"))));
    assert!(
        write_target < lay && lay < disko,
        "the mesh's overrides must ride the clone disko formats from"
    );
    assert!(
        disko < register,
        "the registration comes after destructive work, never before"
    );
    assert!(
        lay_flake < register,
        "the tree is on the disk when it is recorded"
    );
    match &acts[register] {
        Step::Custom(Extra::RegisterProvision(stage, _, mirror, name)) => {
            assert_eq!(stage.as_os_str(), "/run/losos-provision");
            assert_eq!(mirror.as_str(), "https://mirror.example.org/mesh.git");
            assert_eq!(name.as_str(), "box-1");
        }
        other => panic!("expected the registration, got {other:?}"),
    }
}

/// The stock plan carries no provision actions; the trio is complete or
/// the plan refuses at all.
#[test]
fn a_provision_needs_its_mirror_its_name_and_a_full_install() {
    let stage = PathBuf::from("/run/losos-provision");
    let stage_opts = |m: Option<&str>, n: Option<&str>| Options {
        provision_stage: Some(stage.clone()),
        mirror: m.map(Into::into),
        box_name: n.map(Into::into),
        ..opts()
    };
    assert_eq!(
        plan_install(&stage_opts(None, Some("box-1")), &targets()),
        Err("a provision needs --mirror and a name".to_string())
    );
    assert_eq!(
        plan_install(&stage_opts(Some("https://mirror/x"), None), &targets()),
        Err("a provision needs --mirror and a name".to_string())
    );
    let script = PathBuf::from("/tmp/disko.json");
    let o = Options {
        disko_script: Some(script.clone()),
        ..stage_opts(Some("https://mirror/x"), Some("box-1"))
    };
    assert!(plan_install(&o, &targets())
        .unwrap_err()
        .contains("full install"));
    let o = Options {
        emit_target: Some(PathBuf::from("/tmp/target.nix")),
        ..stage_opts(Some("https://mirror/x"), Some("box-1"))
    };
    assert!(plan_install(&o, &targets())
        .unwrap_err()
        .contains("target file"));
    // No stage set: the plan never behaves as a provision.
    let acts = plan_install(&opts(), &targets()).unwrap().0;
    assert!(!acts
        .iter()
        .any(|a| matches!(a, Step::Custom(Extra::LayProvision(..)))));
    assert!(!acts
        .iter()
        .any(|a| matches!(a, Step::Custom(Extra::RegisterProvision(..)))),);
}
