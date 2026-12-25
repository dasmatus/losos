//! A public key as the payment service gives it.

use super::der;

/// A public key as the payment service gives it.
pub(super) struct Rsa;

impl Rsa {
    /// A PKCS#1 `RSAPublicKey`: a SEQUENCE of the modulus, 1024 bits or more, and
    /// the exponent, with nothing after it.
    pub(super) fn rsa_public_key(key: &[u8]) -> bool {
        let Some((0x30, body, [])) = der(key) else {
            return false;
        };
        let Some((0x02, modulus, rest)) = der(body) else {
            return false;
        };
        let Some((0x02, exponent, [])) = der(rest) else {
            return false;
        };
        modulus.len() >= 128 && !exponent.is_empty()
    }

    /// The `RSAPublicKey` inside a `SubjectPublicKeyInfo`, if `der_bytes` is one.
    pub(super) fn spki_rsa_key(der_bytes: &[u8]) -> Option<&[u8]> {
        let (0x30, spki, _) = der(der_bytes)? else {
            return None;
        };
        let (0x30, _algorithm, rest) = der(spki)? else {
            return None;
        };
        let (0x03, bits, _) = der(rest)? else {
            return None;
        };
        let (0, key) = bits.split_first()? else {
            return None;
        };
        Some(key)
    }
}
