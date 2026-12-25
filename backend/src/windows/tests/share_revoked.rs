use super::*;
use crate::signon::token::Token;

/// A password made here: one written in would read as a real secret.
fn password() -> Secret {
    Secret::new(
        Token::fresh(&crate::ring_crypto::RingCrypto)
            .unwrap()
            .expose(),
    )
}

/// A box whose `smbcontrol` writes down what it was told.
fn told() -> (Box_, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let mut b = setup();
    let log = b.root.join("told");
    let program = b.root.join("smbcontrol");
    let script = format!("#!/bin/sh\necho \"$*\" >> {}\n", log.display());
    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    b.w.smbcontrol = Some(program);
    (b, log)
}

#[test]
fn an_old_sign_in_goes_even_when_the_shares_cannot_be_written() {
    let b = setup();
    let eva = account("eva", "$argon-2", &[]);
    let oma = account("oma", "$argon-3", &[]);
    let both = [eva.clone(), oma.clone()];
    b.w.learn(&eva, &password(), &both);
    b.w.learn(&oma, &password(), &both);
    // Nothing for the people who stay can be written without the cloud.
    std::fs::remove_dir_all(b.root.join("cloud")).unwrap();
    let mut out = eva.clone();
    out.set_disabled(true);
    b.w.sync(&[out, oma]).unwrap();
    let passwd = read(b.root.join("windows/smbpasswd"));
    assert!(passwd.starts_with("losos-win-oma:") && passwd.lines().count() == 1);
    let shares = read(b.root.join("windows/shares.conf"));
    assert!(!shares.contains("eva"), "{shares}");
    assert!(shares.contains("[oma]") && shares.trim_end().ends_with("[global]"));
}

#[test]
fn a_share_taken_away_is_closed_for_whoever_is_connected() {
    let (b, log) = told();
    let eva = account("eva", "$argon-2", &[]);
    let oma = account("oma", "$argon-3", &[]);
    let both = [eva.clone(), oma.clone()];
    b.w.learn(&eva, &password(), &both);
    b.w.learn(&oma, &password(), &both);
    assert!(!read(log.clone()).contains("close-share"));

    let held = account("eva", "$argon-2", &[TWO_FACTOR]);
    std::fs::remove_file(&log).unwrap();
    b.w.sync(&[held, oma.clone()]).unwrap();
    let lines = read(log.clone());
    assert!(
        lines.starts_with("all reload-config\nall close-share eva\n"),
        "{lines}"
    );
    assert!(!lines.contains("close-share oma"), "{lines}");

    // A new password: whoever is in with the old one is out.
    std::fs::remove_file(&log).unwrap();
    b.w.sync(&[account("oma", "$argon-4", &[])]).unwrap();
    assert!(read(log).contains("all close-share oma\n"));
}
