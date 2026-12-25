use super::*;

#[test]
fn viewing_keys_pass_and_secrets_are_refused_by_name() {
    // Shapes only: none of these is anybody's key.
    assert!(check("uview1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq").is_ok());
    assert!(check("  uivk1qpzry9x8gf2tvdw0s3jn54khce6mua7l ").is_ok());
    assert!(check("uviewregtest1qqqqqqqqqqqqqqqq").is_ok());
    for secret in [
        "secret-orchard-sk-main1qqqqqqqqqqqqqqqqqqqqqqqq",
        "secret-extended-key-main1qqqqqqqqqqqqqqqqqqqqqq",
        "zxsk1notarealkeyonlytheshapeofone",
    ] {
        assert_eq!(check(secret), Err(SPENDING), "{secret}");
    }
    assert_eq!(check(&["zoo"; 24].join(" ")), Err(SEED));
    assert!(check("zxviews1qqqq").unwrap_err().contains("Sapling"));
    // An address, a WIF-shaped string, mixed case, a stray character.
    for not_a_key in [
        "u1qqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        "KzNotARealKeyOnlyTheShapeOfOneNotARealKeyOnlyTheSh",
        "uview1QQQQQQQQQQQQ",
        "uview1qqqqqqqqqbqqq",
        "",
    ] {
        assert!(check(not_a_key).is_err(), "{not_a_key}");
    }
}
