use alloc::{vec, vec::Vec};

use sha2::{Digest, Sha256};

use super::*;
use crate::gateway::tpm_answers::TpmAnswers;
use crate::gateway::tpm_keys::TpmKeys;

#[test]
fn the_keys_parse_and_their_names_are_what_the_tpm_said() {
    let ek = Public::from_tpm2b(&TpmKeys::EkPub.bytes()).unwrap();
    assert!(matches!(
        *ek.key(),
        Key::Rsa {
            bits: 2048,
            exponent: 65_537,
            symmetric: Some((6, 128)),
            ..
        }
    ));
    let ak = Public::from_tpm2b(&TpmKeys::AkPub.bytes()).unwrap();
    ak.check_attestation_key().unwrap();
    assert_eq!(ak.name().unwrap(), TpmAnswers::AkName.bytes());
    assert_eq!(ak.to_tpm2b(), TpmKeys::AkPub.bytes());
    // An EK is a decryption key: never an attestation key.
    assert!(ek.check_attestation_key().is_err());
}

#[test]
fn the_quote_verifies_and_carries_the_nonce_and_the_pcr_digest() {
    let ak = Public::from_tpm2b(&TpmKeys::AkPub.bytes()).unwrap();
    let attest_bytes = TpmAnswers::Attest.bytes();
    let sig = QuoteSignature::parse(&TpmAnswers::Sig.bytes()).unwrap();
    sig.verify(&ak, &attest_bytes).unwrap();
    let attest = Attest::parse(&attest_bytes).unwrap();
    assert_eq!(*attest.extra_data(), TpmAnswers::Qualifying.bytes());
    assert_eq!(
        *attest.selection(),
        vec![(Algorithm::Sha256.id(), vec![4, 11, 15])]
    );
    let values = TpmAnswers::PcrValues.bytes();
    let values: Vec<[u8; 32]> = values
        .chunks(32)
        .map(|c| <[u8; 32]>::try_from(c).unwrap())
        .collect();
    assert_eq!(*attest.pcr_digest(), Pcr::quoted(&values));
    // PCR 15 was extended once, with sha256("hello"), from zero.
    assert_eq!(
        Pcr::new(values[2]),
        Pcr::default().extend(&Sha256::digest(b"hello")),
        "the PCR 15 replay"
    );

    // One flipped bit anywhere and it does not.
    let mut forged = attest_bytes.clone();
    let last = forged.len() - 1;
    forged[last] ^= 1;
    assert!(sig.verify(&ak, &forged).is_err());
    let ek = Public::from_tpm2b(&TpmKeys::EkPub.bytes()).unwrap();
    assert!(sig.verify(&ek, &attest_bytes).is_err());
}

#[test]
fn a_credential_file_round_trips_and_ours_has_the_tools_shape() {
    let theirs = Credential::from_file(&TpmAnswers::CredentialFile.bytes()).unwrap();
    assert_eq!(theirs.to_file(), TpmAnswers::CredentialFile.bytes());

    let ek = Public::from_tpm2b(&TpmKeys::EkPub.bytes()).unwrap();
    let name = TpmAnswers::AkName.bytes();
    let ours = Credential::make(&ek, &name, &[7; 32], &mut rand::rng()).unwrap();
    // The same sizes as the tool's: the HMAC, the encrypted 32-byte
    // secret with its size, and a 2048-bit RSA block.
    assert_eq!(ours.id_object().len(), theirs.id_object().len());
    assert_eq!(
        ours.encrypted_secret().len(),
        theirs.encrypted_secret().len()
    );
    assert_eq!(&ours.id_object()[..4], &theirs.id_object()[..4]);
}

/// Writes a credential for a live TPM's keys, for the vector script
/// to activate on swtpm: `GW_EK` (`tpm2_createek` -u), `GW_NAME`
/// (`tpm2_createak` -n), `GW_OUT`. The secret is 32 bytes of 7.
#[test]
#[ignore = "run by the swtpm vector script"]
fn make_credential_for_a_live_tpm() {
    let read = |name| std::fs::read(std::env::var(name).unwrap()).unwrap();
    let ek = Public::from_tpm2b(&read("GW_EK")).unwrap();
    let made = Credential::make(&ek, &read("GW_NAME"), &[7; 32], &mut rand::rng()).unwrap();
    std::fs::write(std::env::var("GW_OUT").unwrap(), made.to_file()).unwrap();
}

#[test]
fn kdfa_matches_the_specification_example_shape() {
    // Deterministic, sized as asked, and label-sensitive.
    let storage = Credential::kdfa(&[1; 32], "STORAGE", b"name", 128);
    let integrity = Credential::kdfa(&[1; 32], "INTEGRITY", b"name", 128);
    assert_eq!(storage.len(), 16);
    assert_ne!(storage, integrity);
    assert_eq!(Credential::kdfa(&[1; 32], "INTEGRITY", &[], 256).len(), 32);
}

#[test]
fn garbage_is_refused_not_panicked_on() {
    for bytes in [&[][..], &[0, 5, 1][..], &[0xff; 3][..]] {
        assert!(Public::from_tpm2b(bytes).is_err());
        assert!(Attest::parse(bytes).is_err());
        assert!(QuoteSignature::parse(bytes).is_err());
        assert!(Credential::from_file(bytes).is_err());
    }
}
