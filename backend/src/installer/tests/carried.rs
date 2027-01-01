use super::*;
use losos_installer_core::screen::Product;

fn gateway(tpm: bool) -> Options {
    Options {
        tpm,
        carried: Some(Carried::new("/nix/store/x-systems".into())),
        ..opts()
    }
}

/// The edge gateway's stick installs with no network: nothing is cloned, and
/// nothing is left for nix to evaluate.
#[test]
fn a_carried_system_needs_no_clone() {
    let acts = plan_install(&gateway(true), &targets()).unwrap().0;
    assert!(!acts.iter().any(|a| matches!(
        a,
        Step::FetchConfig(..) | Step::WriteFile(..) | Step::LayConfig(..)
    )));
    assert!(acts.contains(&Step::Install(
        System::Closure("/nix/store/x-systems/uefi-tpm".into()),
        PathBuf::from("/tmp/losos-flake"),
        PathBuf::from("/mnt"),
    )));
}

#[test]
fn the_layout_finds_its_disks_before_it_runs() {
    let acts = plan_install(&gateway(false), &targets()).unwrap().0;
    let point = index_of(
        &acts,
        |a| matches!(a, Step::Custom(Extra::PointDrives(links)) if links.len() == 3 && links[0].1 == "/dev/vdb"),
    );
    let format = index_of(
        &acts,
        |a| matches!(a, Step::Format(Format::Script(s), _) if s == Path::new("/nix/store/x-systems/layouts/uefi-3")),
    );
    assert!(point < format && format < acts.len());
}

/// The bootloader reads the key for the initrd from the target's /etc/keys,
/// and with a chip the volume's own copy is in the same place.
#[test]
fn the_key_is_on_the_encrypted_root_either_way() {
    for tpm in [true, false] {
        let acts = plan_install(&gateway(tpm), &targets()).unwrap().0;
        let key = index_of(
            &acts,
            |a| matches!(a, Step::CopySecret(_, d) if d == Path::new("/mnt/etc/keys/persist-keyfile")),
        );
        assert!(key < index_of(&acts, |a| matches!(a, Step::Install(..))));
        let enrolled = acts.iter().any(|a| matches!(a, Step::EnrollTpm(..)));
        assert_eq!(enrolled, tpm);
    }
}

#[test]
fn a_carried_system_refuses_what_it_cannot_take() {
    let sealed = Options {
        tang: vec![home_tang()],
        ..gateway(true)
    };
    assert!(plan_install(&sealed, &targets()).is_err());
    let many: Vec<BlockDev> = ('b'..='j')
        .map(|letter| disk(&format!("sd{letter}"), 2 * gi(), vec![]))
        .collect();
    let refused = plan_install(&gateway(true), &many).unwrap_err();
    assert!(refused.contains("not 9"), "{refused}");
}

#[test]
fn only_a_medium_with_a_system_names_the_gateway() {
    assert_eq!(gateway(true).product(), Product::Gateway);
    assert_eq!(gateway(true).first_name(), "losos-edge");
    assert_eq!(opts().product(), Product::Box);
}

/// `nixos-install` must be given the system itself, never the link to it.
#[test]
fn a_link_on_the_medium_is_followed_to_its_system() {
    let medium = tempfile::tempdir().unwrap();
    let system = medium.path().canonicalize().unwrap().join("system");
    let link = medium.path().join("uefi-tpm");
    std::fs::create_dir(&system).unwrap();
    std::os::unix::fs::symlink(&system, &link).unwrap();
    assert_eq!(Options::store_path(link.display().to_string()), system);
}
