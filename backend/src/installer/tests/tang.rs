use super::*;

#[test]
fn tang_mode_binds_with_clevis_instead_of_a_token_and_stages_the_jwe() {
    let o = Options {
        tpm: true,
        tang: vec![home_tang()],
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    // No systemd TPM2 token: disko.nix leaves tpm2-device= off crypttab
    // in this mode, and a token nobody reads is one more way in.
    assert!(!acts.iter().any(|a| matches!(a, Step::EnrollTpm(..))));
    let pos = |f: &dyn Fn(&Step<Extra>) -> bool| acts.iter().position(f).unwrap();
    let disko = pos(&|a| matches!(a, Step::Format(Format::Flake(_), _)));
    let bind = pos(&|a| matches!(a, Step::SealClevis(..)));
    let install = pos(&|a| matches!(a, Step::Install(..)));
    assert!(disko < bind && bind < install, "{acts:?}");
    let Step::SealClevis(key, jwe, ClevisPolicy(policy)) = &acts[bind] else {
        unreachable!()
    };
    assert_eq!(key, &PathBuf::from("/etc/keys/persist-keyfile"));
    assert_eq!(jwe, &PathBuf::from("/etc/keys/persist.jwe"));
    let policy: serde_json::Value = serde_json::from_str(policy).unwrap();
    assert_eq!(policy["t"], 2);
    assert_eq!(policy["pins"]["tpm2"], serde_json::json!({}));
    assert_eq!(policy["pins"]["sss"]["t"], 1);
    assert_eq!(
        policy["pins"]["sss"]["pins"]["tang"][0]["url"],
        "http://tang.lan:7500"
    );
    // The keyfile stays only inside /persist; the JWE goes to both places,
    // the chroot copy before nixos-install bakes it into the initrd.
    let copies: Vec<(usize, &PathBuf)> = acts
        .iter()
        .enumerate()
        .filter_map(|(i, a)| match a {
            Step::CopySecret(_, dst) => Some((i, dst)),
            _ => None,
        })
        .collect();
    let dsts: Vec<&PathBuf> = copies.iter().map(|(_, d)| *d).collect();
    assert_eq!(
        dsts,
        vec![
            &PathBuf::from("/mnt/etc/keys/persist.jwe"),
            &PathBuf::from("/mnt/persist/etc/keys/persist-keyfile"),
            &PathBuf::from("/mnt/persist/etc/keys/persist.jwe"),
        ]
    );
    assert!(copies.iter().all(|(i, _)| *i < install));
    // The target file names the server, so rebuilds keep the mode.
    let target = acts
        .iter()
        .find_map(|a| match a {
            Step::WriteFile(_, t) => Some(t.clone()),
            _ => None,
        })
        .unwrap();
    assert!(target.contains(
        "  losos.tpm.tang = [\n    { url = \"http://tang.lan:7500\"; thumbprint = \"x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk\"; }\n  ];\n"
    ));
}

#[test]
fn tang_without_the_tpm_is_refused_before_any_disk_is_touched() {
    let o = Options {
        tpm: false,
        tang: vec![home_tang()],
        ..opts()
    };
    assert!(plan_install(&o, &targets()).unwrap_err().contains("TPM2"));
}
