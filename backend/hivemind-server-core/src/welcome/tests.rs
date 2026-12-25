use alloc::vec;

use losos_hivemind::hybrid::{HybridSignature, KemCiphertext};
use losos_hivemind::Error;

use super::Welcome;

#[test]
fn a_welcome_comes_back_whole_or_not_at_all() {
    let sent = Welcome {
        nonce: [1; 32],
        ciphertext: KemCiphertext {
            ecdh: vec![2; 3],
            mlkem: vec![3; 5],
        },
        signature: HybridSignature {
            ecdsa: vec![4; 2],
            mldsa: vec![5; 7],
        },
    };
    let mut bytes = sent.encode();
    assert_eq!(bytes.len(), 32 + (8 + 3) + (8 + 5) + (8 + 2) + (8 + 7));
    assert_eq!(Welcome::decode(&bytes), Ok(sent));
    for cut in [0, 31, 40, bytes.len() - 1] {
        assert_eq!(Welcome::decode(&bytes[..cut]), Err(Error::Malformed));
    }
    bytes.push(0);
    assert_eq!(Welcome::decode(&bytes), Err(Error::Malformed));
}
