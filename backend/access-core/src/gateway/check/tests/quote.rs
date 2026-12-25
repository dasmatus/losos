use super::*;

#[test]
fn fees_must_be_two_and_two_on_our_networks_only() {
    let fees = |l: u32, o: u32| Fees::build().losos_bps(l).owner_bps(o).losos(ours()).done();
    let owner = BTreeMap::from([("base".to_string(), base_address().to_string())]);
    fees(200, 200).check(&owner, &ours()).unwrap();
    assert!(fees(100, 300).check(&owner, &ours()).is_err());
    let solana = BTreeMap::from([("solana".to_string(), "x".to_string())]);
    assert!(fees(200, 200).check(&solana, &ours()).is_err());
    // Case does not make an EVM address another address.
    let mut upper = fees(200, 200);
    upper.losos_mut().insert(
        "base".into(),
        "0x1111111111111111111111111111111111111111"
            .to_uppercase()
            .replace("0X", "0x"),
    );
    upper.check(&owner, &ours()).unwrap();
}

/// A quote from swtpm: its qualifying data is a fixed value, not one
/// derived from a nonce, so judging it stops at the binding check. The
/// rest of [`Introduced::judge`] runs in `nix/tests/edge-gateway-tpm.nix`.
#[test]
fn a_quote_for_another_nonce_is_forged_and_a_wrong_secret_too() {
    let intro = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge_key(), ours()),
        &anchors(),
    )
    .unwrap();
    let (ch, _) = intro.challenge(test_nonce(), &mut rand::rng()).unwrap();
    let values = TpmAnswers::PcrValues.bytes();
    let pcrs = BTreeMap::from([
        ("4".to_string(), hex::encode(&values[..32])),
        ("11".to_string(), hex::encode(&values[32..64])),
        ("15".to_string(), hex::encode(&values[64..])),
    ]);
    let mut answer = AttestAnswer::build()
        .secret(hex::encode(ch.secret()))
        .attest(TpmAnswers::Attest.hex().into())
        .signature(TpmAnswers::Sig.hex().into())
        .pcrs(pcrs)
        .event_log(String::new())
        .done();
    let r = intro
        .judge(test_nonce(), &ch, &answer, TpmKeys::AkPub.hex(), &anchors())
        .unwrap_err();
    assert_eq!(
        r,
        Refusal::Forged("the quote is not for this nonce and edge key")
    );
    assert!(r.tampered());

    answer.set_secret(hex::encode([0u8; 32]));
    let r = intro
        .judge(test_nonce(), &ch, &answer, TpmKeys::AkPub.hex(), &anchors())
        .unwrap_err();
    assert_eq!(
        r,
        Refusal::Forged("the attestation key is not in the certified TPM")
    );

    answer.set_secret(hex::encode(ch.secret()));
    let r = intro
        .judge(test_nonce(), &ch, &answer, TpmKeys::EkPub.hex(), &anchors())
        .unwrap_err();
    assert!(r.tampered());

    // One changed bit in what was signed is a forgery, not a bad message.
    let mut attest = TpmAnswers::Attest.bytes();
    if let Some(last) = attest.last_mut() {
        *last ^= 1;
    }
    answer.set_attest(hex::encode(attest));
    let r = intro
        .judge(test_nonce(), &ch, &answer, TpmKeys::AkPub.hex(), &anchors())
        .unwrap_err();
    assert_eq!(
        r,
        Refusal::Forged("the quote is not signed by the attestation key")
    );
}

#[test]
fn pcr15_is_one_extend_of_the_settings_hash() {
    assert_eq!(
        Measured::expected_pcr15("hello"),
        Pcr::default().extend(&Sha256::digest(b"hello")).value()
    );
    let pem = format!(
        "junk\n-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n",
        STANDARD.encode(TpmKeys::CaCert.bytes())
    );
    assert_eq!(Anchors::certificates(&pem).len(), 1);
}

/// The real bundle (Microsoft's TrustedTpm.cab as PEM, `.#losos-tpm-roots`):
/// `LOSOS_TPM_ROOTS=… cargo test -- --ignored`.
#[test]
#[ignore = "needs the TPM makers' bundle"]
fn the_makers_bundle_parses_into_roots_and_intermediates() {
    let path = std::env::var("LOSOS_TPM_ROOTS").expect("LOSOS_TPM_ROOTS");
    let pem = std::fs::read_to_string(path).unwrap();
    let a = Anchors::from_texts(&pem, "[]", "{}").unwrap();
    assert!(a.tpm_roots().len() > 30, "{} roots", a.tpm_roots().len());
    assert!(
        a.tpm_intermediates().len() > 2000,
        "{} intermediates",
        a.tpm_intermediates().len()
    );
    assert_ne!(
        *a.tpm_intermediates(),
        [] as [x509_cert::certificate::CertificateInner; 0]
    );
}
