use alloc::format;

use crate::Held;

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
