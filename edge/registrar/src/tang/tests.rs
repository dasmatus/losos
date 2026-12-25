use super::*;

#[test]
fn the_thumbprint_is_rfc_7638() {
    // RFC 7638's own example is RSA; this one is checked against
    // `jose jwk thp -a S256` (jose 14) on a key tangd-keygen made.
    let jwk = serde_json::json!({
        "alg": "ES512", "crv": "P-521", "key_ops": ["sign", "verify"], "kty": "EC",
        "x": "AReszPc8FGJszptYKTZIbVfSA1ldFUEYQZDSXzYcsXmr_G6JZgJp3Bs_vBDejcpcllZtlqTQkhnu6js-se559Ex5",
        "y": "ARnhS4nryb1uKUSw6sCjpnypGctlfkc-OjA1Op0m05bRs64QiXvci4fxkmnQNYVkFkZ366mrzOr7vWnmanTuhcQw",
    });
    assert_eq!(
        Thumbprint::ec_thumbprint(&jwk).as_deref(),
        Some("0_JX_0smhrUKXWw8gE19kBbQBY-Nk7-c6Qssa5xtbGs")
    );
    assert_eq!(
        Thumbprint::ec_thumbprint(&serde_json::json!({ "kty": "RSA" })),
        None
    );
}

#[test]
fn the_lost_secret_ignores_case_and_spaces() {
    let code = "6f1c2a8e-4b3d-4f0a-9c1e-2d7b5a9e8f10";
    assert_eq!(
        lost_secret(code),
        lost_secret(&format!("  {}\n", code.to_uppercase()))
    );
    assert_ne!(lost_secret(code), sha256_hex(code.as_bytes()));
    assert!(is_hex64(&lost_secret(code)));
}

#[test]
fn ids_and_key_ids_keep_to_their_alphabets() {
    assert!(valid_id("0123456789abcdef0123456789abcdef"));
    assert!(!valid_id("0123456789ABCDEF0123456789abcdef"));
    assert!(!valid_id("../../etc/passwd"));
    assert!(valid_kid("0_JX_0smhrUKXWw8gE19kBbQBY-Nk7-c6Qssa5xtbGs"));
    assert!(!valid_kid("a/b"));
    assert!(!valid_kid(""));
    assert!(!valid_kid(&"a".repeat(129)));
}

#[test]
fn an_answer_splits_into_status_type_and_body() {
    let a = parse_answer(
        b"HTTP/1.1 200 OK\r\nContent-Type: application/jose+json\r\nContent-Length: 2\r\n\r\n{}",
    )
    .unwrap();
    assert_eq!(a.status, 200);
    assert_eq!(a.content_type.as_deref(), Some("application/jose+json"));
    assert_eq!(a.body, b"{}");
    assert!(parse_answer(b"garbage").is_err());
}
