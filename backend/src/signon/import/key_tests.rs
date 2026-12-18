//! Authelia's key and its base32 secrets: what Authelia writes reads
//! back, and a key that does not open its check value carries nothing.

use super::authelia::AutheliaDb;
use super::base32::Base32;
use super::carry::Carry;
use super::source::Source;
use crate::signon::factor::seal::SealKey;

#[test]
fn base32_reads_what_authelia_writes() {
    assert_eq!(
        Base32::decode("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").as_deref(),
        Some(&b"12345678901234567890"[..])
    );
    assert_eq!(
        Base32::decode("gezdgnbv===").as_deref(),
        Some(&b"12345"[..])
    );
    assert_eq!(Base32::decode("not base32!"), None);
}

#[test]
fn a_wrong_key_carries_nothing() {
    let dir = tempfile::tempdir().expect("dir");
    AutheliaDb::make(
        &dir.path().join("db.sqlite3"),
        29,
        "5f1c0e9a7b2d4c6e8f0a1b3c5d7e9f1a",
    );
    let source = Source::open(&dir.path().join("db.sqlite3")).expect("source");
    let wrong = "0000000000000000000000000000000000000000000000000000000000000000";
    assert!(Carry::new(
        source,
        wrong.as_bytes(),
        SealKey::from_material(&[3_u8; 40]).expect("key"),
        1
    )
    .is_err());
    let missing = Source::open(&dir.path().join("none.sqlite3"));
    assert!(missing.is_err());
}
