use alloc::string::String;
use core::fmt::Write as _;

use super::BoxId;
use crate::recovery::Code;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut hex, byte| {
        write!(hex, "{byte:02x}").unwrap();
        hex
    })
}

#[test]
fn sha256_matches_the_fips_vectors() {
    assert_eq!(
        hex(&BoxId::sha256(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex(&BoxId::sha256(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        hex(&BoxId::sha256(
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        )),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn the_box_uuid_never_changes() {
    // The edge stores this value; a different hash would orphan every
    // seller and every domain.
    assert_eq!(
        BoxId::uuid("3f2b8c1e-7a4d-4e9b-9c15-0d6a2b7e4f31"),
        "62ade026-4e00-4559-94de-8e82cc8abb99"
    );
}

#[test]
fn the_box_uuid_is_a_stable_canonical_uuid() {
    let code = "3f2b8c1e-7a4d-4e9b-9c15-0d6a2b7e4f31";
    let id = BoxId::uuid(code);
    assert_eq!(id, BoxId::uuid(code));
    assert!(
        Code::is_well_formed(&id),
        "generated box UUID is not well formed"
    );
    assert_ne!(id, BoxId::uuid("0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"));
}

#[test]
fn the_box_uuid_does_not_contain_the_recovery_code() {
    let code = "3f2b8c1e-7a4d-4e9b-9c15-0d6a2b7e4f31";
    let id = BoxId::uuid(code);
    assert_ne!(id, code);
    assert!(!id.contains(&code[..8]));
}
