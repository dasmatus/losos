use super::*;
use k256::ecdsa::SigningKey;

fn sign(key: &SigningKey, digest: &[u8; 32]) -> String {
    let (sig, recid) = key.sign_prehash_recoverable(digest);
    let mut out = sig.to_bytes().to_vec();
    out.push(27 + u8::from(recid));
    format!("0x{}", crate::identity::to_hex(&out))
}

#[test]
fn the_digest_is_the_contracts() {
    // Built by hand with `cast keccak` and `cast abi-encode` from the
    // contract's domain and type strings.
    let escrow =
        crate::stablecoin::address_bytes("0x5615dEB798BB3E4dFa0139dFa1b3D433Cc23b72f").unwrap();
    let d = evm_digest(31337, escrow, 1, 0);
    assert_eq!(
        crate::identity::to_hex(&d),
        "133d6c0eebdd8695575a8241a3a36bfa091c7648e7e52111382e2188233b7e21"
    );
    assert_ne!(d, evm_digest(31337, escrow, 1, 1));
    assert_ne!(d, evm_digest(31337, escrow, 2, 0));
    assert_ne!(d, evm_digest(1, escrow, 1, 0));
}

#[test]
fn a_signature_recovers_only_in_its_one_form() {
    let key = SigningKey::from_slice(&[7u8; 32]).unwrap();
    let me = address_of(key.verifying_key());
    let digest = evm_digest(84532, [9u8; 20], 3, 5);
    let sig = sign(&key, &digest);
    assert_eq!(evm_signer(&digest, &sig).as_deref(), Some(me.as_str()));
    // Another decision recovers someone else.
    let other = evm_digest(84532, [9u8; 20], 3, 6);
    assert_ne!(evm_signer(&other, &sig).as_deref(), Some(me.as_str()));
    // v as 0 or 1, a high s, a short signature: refused.
    let mut raw = decode_hex(&sig).unwrap();
    let v = raw[64];
    raw[64] = v - 27;
    assert!(evm_signer(&digest, &format!("0x{}", crate::identity::to_hex(&raw))).is_none());
    raw[64] = v;
    let s = Signature::from_slice(&raw[..64]).unwrap();
    let (r, s) = s.split_scalars();
    let high = Signature::from_scalars(r, -*s).unwrap();
    let mut flipped = high.to_bytes().to_vec();
    flipped.push(if v == 27 { 28 } else { 27 });
    assert!(evm_signer(&digest, &format!("0x{}", crate::identity::to_hex(&flipped))).is_none());
    assert!(evm_signer(&digest, "0x1234").is_none());
}

#[test]
fn keys_have_one_written_form() {
    let k = BoxKeys::parse("0xAbCDEF0123456789abcdef0123456789ABCDEF01", None).unwrap();
    assert_eq!(k.evm, "0xabcdef0123456789abcdef0123456789abcdef01");
    assert!(BoxKeys::parse("0x0000000000000000000000000000000000000000", None).is_err());
    assert!(BoxKeys::parse("0x12", None).is_err());
    // A program address is off the curve, so no one holds its key.
    let pda = crate::solana_escrow::Addresses::find_program_address(&[b"box"], &[1u8; 32]).0;
    let pda = crate::solana::base58_encode(&pda);
    assert!(BoxKeys::parse("0xabcdef0123456789abcdef0123456789abcdef01", Some(&pda)).is_err());
    let pair = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[3u8; 32]).unwrap();
    let sol = crate::solana::base58_encode(ring::signature::KeyPair::public_key(&pair).as_ref());
    let k = BoxKeys::parse("0xabcdef0123456789abcdef0123456789abcdef01", Some(&sol)).unwrap();
    assert_eq!(k.of(crate::stablecoin::Family::Solana), Some(sol.as_str()));
}

#[test]
fn a_solana_decision_is_the_programs_message() {
    let pair = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[5u8; 32]).unwrap();
    let key = crate::solana::base58_encode(ring::signature::KeyPair::public_key(&pair).as_ref());
    let m = solana_message(&[1u8; 32], 7);
    assert_eq!(&m[..24], b"losos-escrow decision v1");
    let sig = crate::solana::base58_encode(pair.sign(&m).as_ref());
    assert!(solana_verifies(&key, &m, &sig));
    assert!(!solana_verifies(&key, &solana_message(&[1u8; 32], 8), &sig));
}

#[test]
fn each_step_asks_its_own_box() {
    use crate::market::EscrowStep;
    assert_eq!(refund_of(EscrowStep::Release, 20, None), Some(0));
    assert_eq!(refund_of(EscrowStep::Refund, 20, None), Some(20));
    assert_eq!(refund_of(EscrowStep::Split, 20, Some(5)), Some(5));
    assert_eq!(refund_of(EscrowStep::Held, 20, None), None);
    assert_eq!(favoured(0), Side::Seller);
    assert_eq!(favoured(5), Side::Buyer);
}
