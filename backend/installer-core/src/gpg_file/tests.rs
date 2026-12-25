use super::GpgFile;

#[test]
fn a_blank_file_is_skipped_and_a_key_is_trimmed() {
    let file = GpgFile("/k.asc");
    assert_eq!(file.key(" \n\n"), Ok(None));
    assert_eq!(
        file.key("\n-----BEGIN PGP PUBLIC KEY BLOCK-----\nx\n"),
        Ok(Some("-----BEGIN PGP PUBLIC KEY BLOCK-----\nx"))
    );
}

#[test]
fn a_refusal_names_the_file() {
    let file = GpgFile("/k.asc");
    assert_eq!(
        file.key("hello").unwrap_err(),
        "the GPG key /k.asc cannot be seeded: it is not an armoured public key (gpg --armor --export <id>)"
    );
    assert_eq!(
        file.unreadable("not found"),
        "reading the GPG key /k.asc: not found"
    );
}

#[test]
fn the_console_names_the_key() {
    assert_eq!(
        GpgFile::<&str>::seeding("AB12", Some("Eva")),
        "losos-install: seeding GPG key AB12 (Eva) for terminal access"
    );
    assert_eq!(
        GpgFile::<&str>::seeding("AB12", None),
        "losos-install: seeding GPG key AB12 (no user id) for terminal access"
    );
}
