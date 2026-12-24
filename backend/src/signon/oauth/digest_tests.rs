//! A client's stretched secret, checked with ring as the service does.

use super::digest::Digest;
use crate::ring_crypto::RingCrypto;
use base64::Engine;

#[test]
fn a_pbkdf2_digest_in_crypt_form_matches() {
    let salt = b"salty salt bytes";
    let mut hash = [0_u8; 64];
    let rounds = std::num::NonZeroU32::new(1000).expect("rounds");
    ring::pbkdf2::derive(
        ring::pbkdf2::PBKDF2_HMAC_SHA512,
        rounds,
        salt,
        b"hunter22",
        &mut hash,
    );
    let ab64 = |bytes: &[u8]| {
        base64::engine::general_purpose::STANDARD_NO_PAD
            .encode(bytes)
            .replace('+', ".")
    };
    let text = format!("$pbkdf2-sha512$1000${}${}", ab64(salt), ab64(&hash));
    let digest = Digest::parse(&text).expect("crypt");
    assert!(digest.matches("hunter22", &RingCrypto));
    assert!(!digest.matches("hunter23", &RingCrypto));
}
