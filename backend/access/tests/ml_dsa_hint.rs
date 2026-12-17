//! CVE-2026-24850: ml-dsa before 0.1.0-rc.4 took a signature whose hint
//! lists the same index twice, so one signature had many valid encodings
//! (a strongly unforgeable scheme must have one).
//! A client key may be ML-DSA-65+Ed25519 (RFC 9980), so this signs with a
//! seeded one through rPGP, repeats a hint index and expects a refusal.

use pgp::composed::{Deserializable, DetachedSignature, KeyType, SecretKeyParamsBuilder};
use pgp::crypto::hash::HashAlgorithm;
use pgp::ser::Serialize;
use pgp::types::{KeyVersion, Password};
use rand::SeedableRng;

/// ML-DSA-65's hint: `OMEGA` index bytes, then one running count per row.
enum Hint {
    Omega = 55,
    Rows = 6,
}

/// The signed text, and one detached signature over it as packet bytes.
struct Signed {
    key: pgp::composed::SignedSecretKey,
    text: Vec<u8>,
}

impl Signed {
    fn new() -> Self {
        let mut rng = rand::rngs::StdRng::seed_from_u64(24850);
        let key = SecretKeyParamsBuilder::default()
            .version(KeyVersion::V6)
            .key_type(KeyType::MlDsa65Ed25519)
            .can_certify(true)
            .can_sign(true)
            .primary_user_id("hint <hint@losos.test>".into())
            .build()
            .unwrap()
            .generate(&mut rng)
            .unwrap();
        let text = b"a call to a box".to_vec();
        Self { key, text }
    }

    /// A fresh signature, as the packet's bytes.
    fn sign(&self, rng: &mut rand::rngs::StdRng) -> Vec<u8> {
        DetachedSignature::sign_binary_data(
            rng,
            &self.key.primary_key,
            &Password::empty(),
            HashAlgorithm::Sha3_256,
            &self.text[..],
        )
        .unwrap()
        .to_bytes()
        .unwrap()
    }

    fn verifies(&self, bytes: &[u8]) -> bool {
        DetachedSignature::from_bytes(bytes)
            .and_then(|sig| sig.verify(&self.key.public_key(), &self.text))
            .is_ok()
    }
}

/// Write one index of a row twice, keeping the hint vector it decodes to:
/// later indices move up a slot and every count from that row on grows by
/// one. A decoder that sets a bit per listed index sees the same hint, so
/// only the strictly-increasing check can refuse it. The ML-DSA signature
/// ends the packet, and the hint ends the ML-DSA signature.
fn repeat_an_index(bytes: &mut [u8]) -> bool {
    let (omega, rows) = (Hint::Omega as usize, Hint::Rows as usize);
    let Some(hint) = bytes.len().checked_sub(omega + rows) else {
        return false;
    };
    let counts = hint + omega;
    let total = usize::from(bytes[counts + rows - 1]);
    let first = (0..rows).find(|&r| usize::from(bytes[counts + r]) > 0);
    let (Some(row), true) = (first, total < omega) else {
        return false;
    };
    bytes.copy_within(hint..hint + total, hint + 1);
    for count in &mut bytes[counts + row..counts + rows] {
        *count += 1;
    }
    true
}

#[test]
fn a_repeated_hint_index_is_refused() {
    let signed = Signed::new();
    let mut rng = rand::rngs::StdRng::seed_from_u64(1);
    let mut tried = 0;
    loop {
        let good = signed.sign(&mut rng);
        assert!(
            signed.verifies(&good),
            "the untouched signature must verify"
        );
        let mut bad = good.clone();
        if repeat_an_index(&mut bad) {
            assert_ne!(bad, good);
            assert!(
                !signed.verifies(&bad),
                "a hint with a repeated index must not verify"
            );
            return;
        }
        tried += 1;
        assert!(tried < 16, "every signature filled the hint");
    }
}
