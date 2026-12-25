use super::*;

#[test]
fn emit_target_writes_and_stops_before_touching_disks() {
    let o = Options {
        emit_target: Some(PathBuf::from("/tmp/detected.nix")),
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    assert!(acts.iter().any(|a| matches!(a, Step::WriteFile(..))));
    for bad in &acts {
        assert!(!matches!(
            bad,
            Step::Format(Format::Flake(_) | Format::Script(_), _)
                | Step::FetchConfig(..)
                | Step::Install(..)
        ));
    }
}

#[test]
fn disko_script_ensures_the_keyfile_and_skips_the_install() {
    let o = Options {
        disko_script: Some(PathBuf::from("/etc/losos/disko-script")),
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    assert!(acts.iter().any(|a| matches!(a, Step::EnsureKeyfile(_))));
    assert!(acts
        .iter()
        .any(|a| matches!(a, Step::Format(Format::Script(_), _))));
    assert!(!acts.iter().any(|a| matches!(a, Step::Install(..))));
}

#[test]
fn tpm_mode_keeps_the_keyfile_off_the_esp_and_enrols_before_installing() {
    let o = Options {
        tpm: true,
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    // Both modes format from the same random keyfile, unattended.
    assert!(acts.iter().any(|a| matches!(a, Step::EnsureKeyfile(_))));
    // The chroot copy is the one the bootloader install bakes into the
    // initrd on the ESP; it must not exist on the TPM path.
    let copies: Vec<&PathBuf> = acts
        .iter()
        .filter_map(|a| match a {
            Step::CopySecret(_, dst) => Some(dst),
            _ => None,
        })
        .collect();
    assert_eq!(
        copies,
        vec![&PathBuf::from("/mnt/persist/etc/keys/persist-keyfile")]
    );
    // The token is sealed from that keyfile, on the header device, after
    // the format and before the slow install.
    let pos = |f: &dyn Fn(&Step<Extra>) -> bool| acts.iter().position(f).unwrap();
    let disko = pos(&|a| matches!(a, Step::Format(Format::Flake(_), _)));
    let enrol = pos(&|a| matches!(a, Step::EnrollTpm(..)));
    let install = pos(&|a| matches!(a, Step::Install(..)));
    assert!(disko < enrol && enrol < install, "{acts:?}");
    assert_eq!(
        acts[enrol],
        Step::EnrollTpm(
            PathBuf::from(LUKS_HEADER_DEVICE),
            PathBuf::from("/etc/keys/persist-keyfile")
        )
    );
    // ...and the store still has to be bound through /persist.
    assert!(acts.iter().any(|a| matches!(a, Step::BindMount(..))));
}
