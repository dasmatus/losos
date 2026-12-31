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

/// A provision lays the staged settings into the clone before disko formats,
/// and the new box trusts the key they are signed with.
#[test]
fn a_provision_installs_with_the_staged_settings() {
    let o = Options {
        provision_stage: Some(PathBuf::from("/run/losos-provision")),
        mesh_keys: vec!["ed25519:k".into()],
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    let lay = index_of(&acts, |a| {
        matches!(a, Step::Custom(Extra::LayProvision(..)))
    });
    let disko = index_of(&acts, |a| matches!(a, Step::Format(Format::Flake(_), _)));
    assert!(
        lay < disko,
        "disko formats from the clone with the settings"
    );
    assert!(acts.iter().any(|a| matches!(a, Step::WriteFile(_, text)
        if text.contains("losos.autoprovision.trustedKeys = [ \"ed25519:k\" ];"))));
}

/// The stock plan carries no provision actions, and a provision is always a
/// whole install.
#[test]
fn a_provision_is_a_full_install() {
    let provision = || Options {
        provision_stage: Some(PathBuf::from("/run/losos-provision")),
        ..opts()
    };
    let o = Options {
        disko_script: Some(PathBuf::from("/tmp/disko.json")),
        ..provision()
    };
    let refused = plan_install(&o, &targets()).unwrap_err();
    assert!(refused.contains("full install"), "{refused}");
    let o = Options {
        emit_target: Some(PathBuf::from("/tmp/target.nix")),
        ..provision()
    };
    let refused = plan_install(&o, &targets()).unwrap_err();
    assert!(refused.contains("target file"), "{refused}");
    let acts = plan_install(&opts(), &targets()).unwrap().0;
    assert!(!acts
        .iter()
        .any(|a| matches!(a, Step::Custom(Extra::LayProvision(..)))));
}
