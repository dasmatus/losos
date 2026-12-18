use super::*;

#[test]
fn no_install_still_binds_so_mnt_is_really_ready() {
    let o = Options {
        no_install: true,
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap();
    assert!(acts.iter().any(|a| matches!(a, InstallAction::RunDisko(_))));
    assert!(acts
        .iter()
        .any(|a| matches!(a, InstallAction::BindMount(..))));
    assert!(!acts
        .iter()
        .any(|a| matches!(a, InstallAction::RunNixosInstall(_))));
    assert!(!acts
        .iter()
        .any(|a| matches!(a, InstallAction::LayFlake(..))));
}

#[test]
fn no_run_ends_with_a_manual_enrolment_hint() {
    // The old TPM path told the owner to run systemd-cryptenroll by hand
    // after the first boot, on a box with no shell. Nothing may say that
    // any more: enrolment is an action in the plan, not a chore.
    for tpm in [false, true] {
        let acts = plan_install(&Options { tpm, ..opts() }, &targets()).unwrap();
        let logs: Vec<&String> = acts
            .iter()
            .filter_map(|a| match a {
                InstallAction::Log(t) => Some(t),
                _ => None,
            })
            .collect();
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
        let acts = plan_install(&Options { tpm, ..opts() }, &targets()).unwrap();
        let logs: Vec<&String> = acts
            .iter()
            .filter_map(|a| match a {
                InstallAction::Log(t) => Some(t),
                _ => None,
            })
            .collect();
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
    let mounted = vec![disk("vda", 8 * GI, vec![part("vda1", &["/"])])];
    assert!(plan_install(&opts(), &mounted).is_err());
}

#[test]
fn explicit_drives_bypass_detection() {
    let o = Options {
        drives: Some(vec!["/dev/nvme0n1".into()]),
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap();
    let rendered = acts.iter().find_map(|a| match a {
        InstallAction::WriteTarget(_, t) => Some(t.clone()),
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
