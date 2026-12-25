use super::*;

fn key(byte: u8) -> MeshKey {
    MeshKey::from_hex(&format!("{byte:02x}").repeat(32)).unwrap()
}

fn text() -> &'static str {
    "{ ... }:\n{\n  losos.hostName = \"mattbox\";\n}\n"
}

#[test]
fn a_seal_verifies_against_the_key_that_made_it() {
    let alpha = key(1);
    let seal = alpha.seal(text(), "alpha", 1_800_000_000);
    let signed = Seal::verify(Some(&seal), text(), &[alpha.public()]).unwrap();
    // `git show` through the installer trims the file; that is the same text.
    assert!(Seal::verify(Some(&seal), text().trim(), &[alpha.public()]).is_ok());
    assert_eq!(signed.box_name, "alpha");
    assert_eq!(signed.at, 1_800_000_000);
    assert_eq!(signed.key, alpha.public());
    assert!(alpha.public().starts_with("ed25519:"));
}

#[test]
fn an_unsigned_or_untrusted_text_is_refused() {
    let alpha = key(1);
    let mallory = key(2);
    assert_eq!(
        Seal::verify(None, text(), &[alpha.public()]),
        Err(Fault::Unsigned)
    );
    let seal = mallory.seal(text(), "alpha", 1);
    assert!(matches!(
        Seal::verify(Some(&seal), text(), &[alpha.public()]),
        Err(Fault::Untrusted { .. })
    ));
    // Nobody trusted at all is the same refusal, never a pass.
    assert!(Seal::verify(Some(&seal), text(), &[]).is_err());
}

#[test]
fn any_change_to_the_text_box_or_time_breaks_the_seal() {
    let alpha = key(1);
    let trusted = [alpha.public()];
    let seal = alpha.seal(text(), "alpha", 100);
    let changed = text().replace("mattbox", "evilbox");
    assert_eq!(
        Seal::verify(Some(&seal), &changed, &trusted),
        Err(Fault::Forged)
    );
    let renamed = seal.replace("box alpha", "box beta");
    assert_eq!(
        Seal::verify(Some(&renamed), text(), &trusted),
        Err(Fault::Forged)
    );
    let redated = seal.replace("at 100", "at 999");
    assert_eq!(
        Seal::verify(Some(&redated), text(), &trusted),
        Err(Fault::Forged)
    );
}

#[test]
fn a_malformed_file_names_the_line() {
    let trusted = [key(1).public()];
    for (bad, line) in [
        ("", "losos mesh signature v1"),
        ("losos mesh signature v1\nbox Not/A/Name\n", "box"),
        ("losos mesh signature v1\nbox alpha\nat soon\n", "at"),
        ("losos mesh signature v1\nbox alpha\nat 1\n", "key"),
    ] {
        assert_eq!(
            Seal::verify(Some(bad), text(), &trusted),
            Err(Fault::Malformed(line))
        );
    }
}

#[test]
fn time_refuses_the_future_and_rollbacks() {
    let signed = Signed {
        box_name: "alpha".into(),
        key: key(1).public(),
        at: 1000,
    };
    assert!(signed.check_time(1000, None).is_ok());
    assert!(signed.check_time(800, Some(1000)).is_ok());
    assert!(signed.check_time(600, None).is_err(), "from the future");
    assert!(signed.check_time(1000, Some(1001)).is_err(), "a rollback");
}

#[test]
fn held_settings_stop_a_take() {
    let local = "{ ... }:\n{\n  losos.hostName = \"a\";\n  losos.cache.substituters = [ \"https://good\" ];\n}\n";
    let same_held = "{ ... }:\n{\n  losos.hostName = \"b\";\n  losos.cache.substituters = [ \"https://good\" ];\n  losos.autoprovision.trustedKeys = [ \"ed25519:x\" ];\n}\n";
    assert_eq!(Held::first_change(local, same_held), None);
    for (line, key) in [
        (
            "losos.cache.substituters = [ \"https://evil\" ];",
            "cache.substituters",
        ),
        (
            "losos.upgradeFlakeUri = \"github:evil/x#install\";",
            "upgradeFlakeUri",
        ),
        (
            "losos.autoprovision.mirror = \"git://evil/m\";",
            "autoprovision.mirror",
        ),
        ("losos.hardening.enable = false;", "hardening.enable"),
        (
            "losos.configRepo.upstream.url = \"https://evil\";",
            "configRepo.upstream.url",
        ),
        ("losos.tag.meshUrl = \"https://evil\";", "tag.meshUrl"),
        (
            "losos.identity.rqlite.peerCertificates = [ \"evil\" ];",
            "identity.rqlite.peerCertificates",
        ),
    ] {
        let remote = local.replace(
            "  losos.cache.substituters = [ \"https://good\" ];",
            &format!("  losos.cache.substituters = [ \"https://good\" ];\n  {line}"),
        );
        let remote = if key == "cache.substituters" {
            local.replace("https://good", "https://evil")
        } else {
            remote
        };
        assert_eq!(Held::first_change(local, &remote).as_deref(), Some(key));
    }
    // A name that merely starts like a held one is not held.
    let tagged = local.replace("losos.hostName = \"a\";", "losos.tag.model = \"x\";");
    assert_eq!(Held::first_change(local, &tagged), None);
}
