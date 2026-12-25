//! RS256 and `EdDSA` passkeys, which the software key of the ceremony tests
//! does not make: signatures from OpenSSL, by keys made for this file.

use super::RingCrypto;
use losos_sign_in_core::crypto::{PublicKey, Signatures};

fn bytes(digits: &str) -> Vec<u8> {
    (0..digits.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&digits[at..at + 2], 16).expect("hex"))
        .collect()
}

fn message() -> &'static [u8] {
    b"signed by a passkey"
}

#[test]
fn an_rs256_signature_passes_for_its_own_message_only() {
    let modulus = bytes(concat!(
        "9e033ed7a0d0aae63c5d884acde0044d445df09add3d10259138cf88a1a0e1a08ddbc782",
        "8d229114fd83daa4dcfaad99875e257baa8caf06b81f59a0694eafb4fb2e845e2186c347",
        "e2a2c7978426a734935739f9c6a795224ff9de3993eef43b29d59c084ecb82fe506e3ec9",
        "f08c12142ca57345a7d4309297a43c0f769bd7e877abc60047b88482e88ac7c7d4a0b825",
        "34d94b69ae0a8ae2e3508556ac9413bae189d2eee0b77e7e87d467450e370db974ef200a",
        "635126b908f17caa4db15b1f582d9b7e9e9ef12d62f46de0a30b228e809a31e02f7abad1",
        "068c6df0adb1e0977fdc12052cbadcb1281eb0522cb08a71778a94f30dfdaf9f8cfe3f89",
        "75c6245b",
    ));
    let signature = bytes(concat!(
        "6fe47e5291a90e99488d1a334e5c126155abbf742c0b14b0bf578561d3302e4303aa1c95",
        "e264544e2c273c8737df3ae0143f2afe990a3ec1f71e04391a68484548db198cc4eed5d6",
        "ed0fb2459ae6e61e501ccef264a47cdac2c536167fbd4fd8fd6da68a63fa9018e13edddc",
        "fe0b33365835d52c9d28e1e4b5a995c45402e718ebce37a41b626564d4a86155b090a8dd",
        "da746ecac9813a76d38332a2d44c555727d4b5884ca18635e00803723803716a3397c9b8",
        "2ccd99ba667c3e3a2235a399748d269b4267cd8315a5fc20357c4572a1e64f77ab4e2394",
        "1165006c0b05456f360272fe32d385e1d47a900bb3baed1556162f7f19f4275e5da2051b",
        "a4bcd4e3",
    ));
    let key = PublicKey::Rs256 {
        modulus: &modulus,
        exponent: &[1, 0, 1],
    };
    assert!(RingCrypto.verifies(key, message(), &signature));
    assert!(!RingCrypto.verifies(key, b"another message", &signature));
    let swapped = PublicKey::Rs256 {
        modulus: &[1, 0, 1],
        exponent: &modulus,
    };
    assert!(!RingCrypto.verifies(swapped, message(), &signature));
}

#[test]
fn an_eddsa_signature_passes_for_its_own_message_only() {
    let point = bytes("e1ec08e62fbb514690489abad515869068def7de505fd8cfa862495cadb40c9a");
    let signature = bytes(concat!(
        "ed25e76393d79cd07d1ba58cdb57cacd7281249668ce8a2627ae2363f7e01f1e40ef64f1",
        "7d7c5a33e97117801310097b83af17f52a254f7bba0c0221fba13103",
    ));
    let key = PublicKey::EdDsa(&point);
    assert!(RingCrypto.verifies(key, message(), &signature));
    assert!(!RingCrypto.verifies(key, b"another message", &signature));
    assert!(!RingCrypto.verifies(PublicKey::Es256(&point), message(), &signature));
}
