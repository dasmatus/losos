use super::*;

/// Made by `tpm2_createek -G rsa` and `tpm2_createak -G ecc -g sha256 -s
/// ecdsa` on swtpm, then a `tpm2_quote -l sha256:4,11,15 -q
/// 00112233…eeff` after extending PCR 15 with sha256("hello").
pub(crate) mod vectors {
    include!("../testdata/swtpm.rs");
}

fn hex(s: &str) -> Vec<u8> {
    hex::decode(s).unwrap()
}

#[test]
fn the_keys_parse_and_their_names_are_what_the_tpm_said() {
    let ek = Public::from_tpm2b(&hex(vectors::EK_PUB)).unwrap();
    assert!(matches!(
        ek.key,
        Key::Rsa {
            bits: 2048,
            exponent: 65_537,
            symmetric: Some((ALG_AES, 128)),
            ..
        }
    ));
    let ak = Public::from_tpm2b(&hex(vectors::AK_PUB)).unwrap();
    check_ak(&ak).unwrap();
    assert_eq!(hex::encode(ak.name().unwrap()), vectors::AK_NAME);
    assert_eq!(ak.to_tpm2b(), hex(vectors::AK_PUB));
    // An EK is a decryption key: never an attestation key.
    assert!(check_ak(&ek).is_err());
}

#[test]
fn the_quote_verifies_and_carries_the_nonce_and_the_pcr_digest() {
    let ak = Public::from_tpm2b(&hex(vectors::AK_PUB)).unwrap();
    let attest_bytes = hex(vectors::ATTEST);
    let sig = Signature::parse(&hex(vectors::SIG)).unwrap();
    verify_quote(&ak, &attest_bytes, &sig).unwrap();
    let attest = Attest::parse(&attest_bytes).unwrap();
    assert_eq!(attest.extra_data, hex(vectors::QUALIFYING));
    assert_eq!(attest.selection, vec![(ALG_SHA256, vec![4, 11, 15])]);
    let values = hex(vectors::PCR_VALUES);
    let values: Vec<[u8; 32]> = values
        .chunks(32)
        .map(|c| <[u8; 32]>::try_from(c).unwrap())
        .collect();
    assert_eq!(attest.pcr_digest, pcr_digest(&values));
    // PCR 15 was extended once, with sha256("hello"), from zero.
    assert_eq!(
        values[2],
        extend(&[0; 32], &Sha256::digest(b"hello")),
        "the PCR 15 replay"
    );

    // One flipped bit anywhere and it does not.
    let mut forged = attest_bytes.clone();
    let last = forged.len() - 1;
    forged[last] ^= 1;
    assert!(verify_quote(&ak, &forged, &sig).is_err());
    let ek = Public::from_tpm2b(&hex(vectors::EK_PUB)).unwrap();
    assert!(verify_quote(&ek, &attest_bytes, &sig).is_err());
}

#[test]
fn a_credential_file_round_trips_and_ours_has_the_tools_shape() {
    let (id, secret) = parse_credential_file(&hex(vectors::CREDENTIAL_FILE)).unwrap();
    assert_eq!(credential_file(&id, &secret), hex(vectors::CREDENTIAL_FILE));

    let ek = Public::from_tpm2b(&hex(vectors::EK_PUB)).unwrap();
    let mut rng = rand::thread_rng();
    let (ours_id, ours_secret) =
        make_credential(&ek, &hex(vectors::AK_NAME), &[7; 32], &mut rng).unwrap();
    // The same sizes as the tool's: the HMAC, the encrypted 32-byte
    // secret with its size, and a 2048-bit RSA block.
    assert_eq!(ours_id.len(), id.len());
    assert_eq!(ours_secret.len(), secret.len());
    assert_eq!(&ours_id[..4], &id[..4]);
}

/// Writes a credential for a live TPM's keys, for the vector script
/// to activate on swtpm: `GW_EK` (`tpm2_createek` -u), `GW_NAME`
/// (`tpm2_createak` -n), `GW_OUT`. The secret is 32 bytes of 7.
#[test]
#[ignore = "run by the swtpm vector script"]
fn make_credential_for_a_live_tpm() {
    let ek = Public::from_tpm2b(&std::fs::read(std::env::var("GW_EK").unwrap()).unwrap()).unwrap();
    let name = std::fs::read(std::env::var("GW_NAME").unwrap()).unwrap();
    let (id, secret) = make_credential(&ek, &name, &[7; 32], &mut rand::thread_rng()).unwrap();
    std::fs::write(
        std::env::var("GW_OUT").unwrap(),
        credential_file(&id, &secret),
    )
    .unwrap();
}

#[test]
fn kdfa_matches_the_specification_example_shape() {
    // Deterministic, sized as asked, and label-sensitive.
    let a = kdfa(&[1; 32], "STORAGE", b"name", &[], 128);
    let b = kdfa(&[1; 32], "INTEGRITY", b"name", &[], 128);
    assert_eq!(a.len(), 16);
    assert_ne!(a, b);
    assert_eq!(kdfa(&[1; 32], "INTEGRITY", &[], &[], 256).len(), 32);
}

#[test]
fn garbage_is_refused_not_panicked_on() {
    for bytes in [&[][..], &[0, 5, 1][..], &[0xff; 3][..]] {
        assert!(Public::from_tpm2b(bytes).is_err());
        assert!(Attest::parse(bytes).is_err());
        assert!(Signature::parse(bytes).is_err());
        assert!(parse_credential_file(bytes).is_err());
    }
}
