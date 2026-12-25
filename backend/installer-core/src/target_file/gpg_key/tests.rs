use super::GpgKey;

#[test]
fn only_an_armoured_public_key_can_be_seeded() {
    let key = "-----BEGIN PGP PUBLIC KEY BLOCK-----\n\nmDMEZ\n=abcd\n-----END PGP PUBLIC KEY BLOCK-----\n";
    assert!(GpgKey::fault(key).is_none());
    assert!(GpgKey::fault("${builtins.exec}").is_some());
    assert!(GpgKey::fault("-----BEGIN PGP PUBLIC KEY BLOCK----- ''").is_some());
    assert!(GpgKey::fault("-----BEGIN PGP PRIVATE KEY BLOCK-----").is_some());
}
