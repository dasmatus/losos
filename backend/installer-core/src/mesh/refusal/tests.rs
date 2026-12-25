use super::Refusal;
use alloc::string::ToString;

#[test]
fn the_signer_must_be_in_the_list_whole() {
    let settings = |value: &str| {
        [
            ("hostName".to_string(), "\"ed25519:abc\"".to_string()),
            ("autoprovision.trustedKeys".to_string(), value.to_string()),
        ]
    };
    let lists = |value| Refusal::lists_signer(&settings(value), "ed25519:abc");
    assert!(lists("[ \"ed25519:x\" \"ed25519:abc\" ]"));
    assert!(!lists("[ \"ed25519:abcd\" ]"));
    assert!(!lists("[ ]"));
    assert!(!Refusal::lists_signer(&[], "ed25519:abc"));
}

#[test]
fn a_mirror_with_nothing_to_give_says_what_is_missing() {
    for (refusal, words) in [
        (
            Refusal::Unreachable { mirror: "git://m", why: "timed out" },
            "the mesh mirror git://m could not be reached (timed out): losos-install cannot learn what the mesh runs",
        ),
        (
            Refusal::NoBranch { mirror: "git://m", branch: "mesh" },
            "the mirror git://m has no branch mesh: nothing to provision from. It is made by the first mesh box's sync (losos.autoprovision.enable), or `losos-ctl install` installs a stock box",
        ),
        (
            Refusal::NoSettings { branch: "mesh", file: "a.nix" },
            "the mirror's mesh has no a.nix: the mesh's shared configuration is missing - let a box's mesh sync seed it",
        ),
    ] {
        assert_eq!(refusal.to_string(), words);
    }
}

#[test]
fn a_configuration_nobody_vouches_for_says_why() {
    for (refusal, words) in [
        (
            Refusal::NoTrustedKey,
            "no mesh key to check the mirror's signature with: pass --mesh-key ed25519:<key> (the `key` of a mesh box's GET /api/config mesh), or build the medium with LOSOS_MESH_KEYS",
        ),
        (
            Refusal::BadSeal("unsigned"),
            "the mesh's shared configuration was not provisioned: unsigned",
        ),
        (
            Refusal::SignerNotListed { signer: "attic", key: "ed25519:k" },
            "the mesh's configuration is signed by attic with ed25519:k, which its own losos.autoprovision.trustedKeys does not list: the box would refuse every later change from it. Add the key on that box and provision again",
        ),
        (
            Refusal::FailsApply("line 3"),
            "the mesh's shared configuration does not pass the Apply gate (line 3); fix it in a mesh box clone, push, and provision again",
        ),
    ] {
        assert_eq!(refusal.to_string(), words);
    }
}
