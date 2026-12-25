use super::*;

#[test]
fn keyfile_mode_bakes_the_key_into_the_initrd_and_never_touches_the_tpm() {
    let acts = plan_install(&opts(), &targets()).unwrap().0;
    assert!(!acts.iter().any(|a| matches!(a, Step::EnrollTpm(..))));
    let copies: Vec<&PathBuf> = acts
        .iter()
        .filter_map(|a| match a {
            Step::CopySecret(_, dst) => Some(dst),
            _ => None,
        })
        .collect();
    assert_eq!(
        copies,
        vec![
            &PathBuf::from("/mnt/etc/keys/persist-keyfile"),
            &PathBuf::from("/mnt/persist/etc/keys/persist-keyfile")
        ]
    );
    // Both copies precede nixos-install: the chroot one is read by the
    // bootloader install.
    let install = acts
        .iter()
        .position(|a| matches!(a, Step::Install(..)))
        .unwrap();
    assert!(acts[..install]
        .iter()
        .any(|a| matches!(a, Step::CopySecret(..))));
}

#[test]
fn disko_script_mode_enrols_the_tpm_too() {
    // nix/tests/tpm.nix drives this seam with swtpm, so the test-mode flow
    // has to seal the token just like the real one, right after the
    // prebuilt script formats.
    let o = Options {
        tpm: true,
        disko_script: Some(PathBuf::from("/etc/losos/disko-script")),
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    let script = acts
        .iter()
        .position(|a| matches!(a, Step::Format(Format::Script(_), _)))
        .unwrap();
    // The "sealing" line is the console's now, said as the step runs.
    assert!(matches!(acts[script + 1], Step::EnrollTpm(..)));
    assert!(!acts.iter().any(|a| matches!(a, Step::Install(..))));
}

#[test]
fn tpm_is_the_default_where_a_chip_exists_and_an_error_where_it_is_forced_without_one() {
    assert_eq!(resolve_tpm(None, true), Ok(true));
    assert_eq!(resolve_tpm(None, false), Ok(false));
    assert_eq!(resolve_tpm(Some(false), true), Ok(false));
    assert_eq!(resolve_tpm(Some(true), true), Ok(true));
    assert!(resolve_tpm(Some(true), false)
        .unwrap_err()
        .contains("--no-tpm"));
}
