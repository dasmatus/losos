use super::*;

#[test]
fn viewing_keys_pass_and_secrets_are_refused_by_name() {
    // Shapes only: none of these is anybody's key.
    assert!(ZcashKey::check("uview1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq").is_ok());
    assert!(ZcashKey::check("  uivk1qpzry9x8gf2tvdw0s3jn54khce6mua7l ").is_ok());
    assert!(ZcashKey::check("uviewregtest1qqqqqqqqqqqqqqqq").is_ok());
    for secret in [
        "secret-orchard-sk-main1qqqqqqqqqqqqqqqqqqqqqqqq",
        "secret-extended-key-main1qqqqqqqqqqqqqqqqqqqqqq",
        "zxsk1notarealkeyonlytheshapeofone",
    ] {
        assert_eq!(
            ZcashKey::check(secret),
            Err(ZcashKey::spending()),
            "{secret}"
        );
    }
    assert_eq!(
        ZcashKey::check(&["zoo"; 24].join(" ")),
        Err(ZcashKey::seed())
    );
    assert!(ZcashKey::check("zxviews1qqqq")
        .unwrap_err()
        .contains("Sapling"));
    // An address, a WIF-shaped string, mixed case, a stray character.
    for not_a_key in [
        "u1qqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        "KzNotARealKeyOnlyTheShapeOfOneNotARealKeyOnlyTheSh",
        "uview1QQQQQQQQQQQQ",
        "uview1qqqqqqqqqbqqq",
        "",
    ] {
        assert!(ZcashKey::check(not_a_key).is_err(), "{not_a_key}");
    }
}
