use super::*;
use crate::escrow::Hex;
use std::string::String;
use std::vec;

/// Monero's base58 of a 69-byte address payload, for a test address
/// made from known scalars.
fn encode(raw: &[u8]) -> String {
    let mut out = String::new();
    for block in raw.chunks(8) {
        let mut value: u128 = 0;
        for b in block {
            value = (value << 8) | u128::from(*b);
        }
        let mut digits = vec![b'1'; MoneroKey::block_chars()[block.len()]];
        for d in digits.iter_mut().rev() {
            *d = Base58::alphabet()[(value % 58) as usize];
            value /= 58;
        }
        out.push_str(std::str::from_utf8(&digits).unwrap());
    }
    out
}

#[test]
fn the_view_key_passes_and_the_spend_key_never_leaves() {
    let view = Scalar::from_bytes_mod_order([7u8; 32]);
    let spend = Scalar::from_bytes_mod_order([9u8; 32]);
    let mut raw = vec![18u8];
    raw.extend_from_slice(&EdwardsPoint::mul_base(&spend).compress().to_bytes());
    raw.extend_from_slice(&EdwardsPoint::mul_base(&view).compress().to_bytes());
    raw.extend_from_slice(&[0, 0, 0, 0]);
    let address = encode(&raw);
    assert_eq!(address.len(), 95);
    assert_eq!(
        MoneroKey::check(&address, &Hex::encode(&view.to_bytes())),
        Ok(())
    );
    assert_eq!(
        MoneroKey::check(&address, &Hex::encode(&spend.to_bytes())),
        Err("That is the spend key, which stays in your wallet. Paste the private view key")
    );
    let other = Scalar::from_bytes_mod_order([3u8; 32]);
    assert!(MoneroKey::check(&address, &Hex::encode(&other.to_bytes())).is_err());
    assert!(MoneroKey::check(&address, "zz").is_err());
    assert!(MoneroKey::check("4abc", &Hex::encode(&view.to_bytes())).is_err());
}
