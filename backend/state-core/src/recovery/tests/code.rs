use super::*;

#[test]
fn the_version_and_variant_nibbles_are_forced_whatever_the_randomness_says() {
    // All-zero and all-ones input: everything except the six overwritten bits
    // passes straight through, so these two vectors pin the layout exactly.
    assert_eq!(
        Code::from_bytes([0x00; 16]),
        "00000000-0000-4000-8000-000000000000"
    );
    assert_eq!(
        Code::from_bytes([0xff; 16]),
        "ffffffff-ffff-4fff-bfff-ffffffffffff"
    );
}

#[test]
fn the_hex_is_lowercase_and_the_hyphens_are_where_uuids_put_them() {
    let mut bytes = [0u8; 16];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::try_from(i).unwrap() * 17; // 0x00, 0x11, 0x22, ... — every nibble pair legible
    }
    let uuid = Code::from_bytes(bytes);

    assert_eq!(uuid, "00112233-4455-4677-8899-aabbccddeeff");
    assert_eq!(uuid.len(), 36);
    assert!(
        !uuid.chars().any(|c| c.is_ascii_uppercase()),
        "one code must have exactly one spelling: {uuid}"
    );
}

#[test]
fn everything_the_generator_produces_survives_the_validator() {
    // The round trip, over a wide spread of inputs rather than one. A generator
    // and a validator that disagree would mint a fresh code on every single
    // read, which is the worst available bug here and the least visible.
    let mut store = MemoryStore::empty();
    for draw in 0..512 {
        let uuid = Code::from_bytes(store.fresh_bytes().expect("drawing bytes"));
        assert!(Code::is_well_formed(&uuid), "draw {draw} rejected: {uuid}");
    }
}

#[test]
fn the_validator_rejects_everything_that_is_not_a_canonical_v4_uuid() {
    for (why, bad) in [
        ("empty", ""),
        ("too short", "8f3a1c2e-5b7d-4a19-9e06-2c4f8b1d3a5"),
        ("too long", "8f3a1c2e-5b7d-4a19-9e06-2c4f8b1d3a577"),
        ("uppercase", "8F3A1C2E-5B7D-4A19-9E06-2C4F8B1D3A57"),
        ("unhyphenated", "8f3a1c2e5b7d4a199e062c4f8b1d3a5700ff"),
        (
            "hyphens in the wrong places",
            "8f3a1c2e5-b7d-4a19-9e06-2c4f8b1d3a57",
        ),
        ("not hex", "8f3a1c2e-5b7d-4a19-9e06-2c4f8b1d3azz"),
        ("version 1, not 4", "8f3a1c2e-5b7d-1a19-9e06-2c4f8b1d3a57"),
        (
            "no RFC 4122 variant",
            "8f3a1c2e-5b7d-4a19-1e06-2c4f8b1d3a57",
        ),
    ] {
        assert!(!Code::is_well_formed(bad), "accepted a {why} code: {bad:?}");
    }

    assert!(Code::is_well_formed(Good::code()));
    // Every RFC 4122 variant nibble, since those four are easy to get wrong.
    for v in ['8', '9', 'a', 'b'] {
        let code: String = Good::code()
            .char_indices()
            .map(|(i, c)| if i == 19 { v } else { c })
            .collect();
        assert!(Code::is_well_formed(&code), "rejected variant {v}: {code}");
    }
}

#[test]
fn the_code_does_not_appear_in_debug_output() {
    // `tracing` takes `?value`. A derived Debug would put the code in the
    // journal the first time someone added a field to a log line, and that
    // would look exactly like every other log line in the crate.
    let r = Recovery {
        code: Good::code().to_string(),
        minted: true,
    };
    let rendered = format!("{r:?}");

    assert!(
        !rendered.contains(Good::code()),
        "Debug leaked the code: {rendered}"
    );
    assert!(rendered.contains("redacted"));
    assert!(rendered.contains("minted: true"), "lost the useful half");
}

#[test]
fn a_typed_code_is_normalised() {
    assert_eq!(
        Code::typed(" 0F8FAD5B-D9CB-469F-A165-70867728950E \n").as_deref(),
        Some("0f8fad5b-d9cb-469f-a165-70867728950e")
    );
    assert!(Code::typed("not a code").is_none());
}
