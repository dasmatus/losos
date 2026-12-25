use super::*;

/// What the plan says on the console, in order.
fn logs(o: &Options, acts: &[Step<Extra>]) -> Vec<String> {
    acts.iter()
        .filter_map(|a| match a {
            Step::Note(n) => Some(o.note_text(n)),
            Step::Custom(Extra::Log(t)) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn full_path_runs_every_stage() {
    let acts = plan_install(&opts(), &targets()).unwrap().0;
    for want in [
        matches!(acts[0], Step::Note(_)),
        acts.iter().any(|a| matches!(a, Step::EnsureKeyfile(_))),
        acts.iter().any(|a| matches!(a, Step::FetchConfig(..))),
        acts.iter()
            .any(|a| matches!(a, Step::Format(Format::Flake(_), _))),
        acts.iter().any(|a| matches!(a, Step::Install(..))),
        acts.iter().any(|a| matches!(a, Step::LayConfig(..))),
        acts.iter().any(|a| matches!(a, Step::CopySecret(..))),
    ] {
        assert!(want);
    }
}

/// The ordering guarantees. These are the assertions that would have caught
/// the "empty store on first boot" and "bootloader install fails" bugs.
#[test]
fn staging_precedes_nixos_install() {
    let acts = plan_install(&opts(), &targets()).unwrap().0;
    let install = index_of(&acts, |a| matches!(a, Step::Install(..)));
    let bind = index_of(&acts, |a| matches!(a, Step::BindMount(..)));
    let disko = index_of(&acts, |a| matches!(a, Step::Format(Format::Flake(_), _)));
    let lay = index_of(&acts, |a| matches!(a, Step::LayConfig(..)));

    assert!(acts.contains(&Step::BindMount(
        PathBuf::from("/mnt/persist/nix"),
        PathBuf::from("/mnt/nix")
    )));
    assert!(disko < bind, "the bind needs /mnt/persist mounted first");
    assert!(
        bind < install,
        "the store must be bound before it is filled"
    );
    assert!(install < lay);

    let chroot_key = index_of(
        &acts,
        |a| matches!(a, Step::CopySecret(_, d) if d == Path::new("/mnt/etc/keys/persist-keyfile")),
    );
    let persist_key = index_of(
        &acts,
        |a| matches!(a, Step::CopySecret(_, d) if d == Path::new("/mnt/persist/etc/keys/persist-keyfile")),
    );
    assert!(
        chroot_key < install,
        "the chrooted bootloader install reads this path"
    );
    assert!(persist_key < install);
}

#[test]
fn no_install_still_binds_so_mnt_is_really_ready() {
    let o = Options {
        no_install: true,
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    assert!(acts
        .iter()
        .any(|a| matches!(a, Step::Format(Format::Flake(_), _))));
    assert!(acts.iter().any(|a| matches!(a, Step::BindMount(..))));
    assert!(!acts.iter().any(|a| matches!(a, Step::Install(..))));
    assert!(!acts.iter().any(|a| matches!(a, Step::LayConfig(..))));
}

#[test]
fn no_run_ends_with_a_manual_enrolment_hint() {
    // The old TPM path told the owner to run systemd-cryptenroll by hand
    // after the first boot, on a box with no shell. Nothing may say that
    // any more: enrolment is an action in the plan, not a chore.
    for tpm in [false, true] {
        let o = Options { tpm, ..opts() };
        let acts = plan_install(&o, &targets()).unwrap().0;
        let logs = logs(&o, &acts);
        assert!(logs.iter().any(|l| l.contains("done")));
        assert!(!logs.iter().any(|l| l.contains("passphrase")), "{logs:?}");
        assert_eq!(
            logs.iter().any(|l| l.contains("unlock: TPM2")),
            tpm,
            "{logs:?}"
        );
    }
}

#[test]
fn a_keyfile_install_warns_and_the_warning_is_the_last_line_before_done() {
    for tpm in [false, true] {
        let o = Options { tpm, ..opts() };
        let acts = plan_install(&o, &targets()).unwrap().0;
        let logs = logs(&o, &acts);
        let warned = logs.iter().filter(|l| l.as_str() == NO_TPM_WARNING).count();
        assert_eq!(warned, if tpm { 0 } else { 2 }, "{logs:?}");
        if !tpm {
            let n = logs.len();
            assert_eq!(logs[n - 2].as_str(), NO_TPM_WARNING, "{logs:?}");
            assert!(logs[n - 1].contains("done"), "{logs:?}");
        }
    }
}

#[test]
fn no_candidates_is_an_error_not_an_empty_wipe() {
    let mounted = vec![disk("vda", 8 * gi(), vec![part("vda1", &["/"])])];
    assert!(plan_install(&opts(), &mounted).is_err());
}

#[test]
fn explicit_drives_bypass_detection() {
    let o = Options {
        drives: Some(vec!["/dev/nvme0n1".into()]),
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    let rendered = acts.iter().find_map(|a| match a {
        Step::WriteFile(_, t) => Some(t.clone()),
        _ => None,
    });
    assert!(rendered.unwrap().contains("/dev/nvme0n1"));
}

#[test]
fn empty_drives_list_is_rejected() {
    let o = Options {
        drives: Some(vec![]),
        ..opts()
    };
    assert!(plan_install(&o, &targets()).is_err());
}
