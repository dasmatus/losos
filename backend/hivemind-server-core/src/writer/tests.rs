use alloc::vec;

use losos_hivemind::hybrid::SignPublic;

use super::WriterId;

/// Another id for the same key would make every box a stranger in the
/// version vectors it already wrote.
#[test]
fn a_key_keeps_its_id() {
    let public = SignPublic {
        ecdsa: vec![1; 33],
        mldsa: vec![2; 8],
    };
    assert_eq!(WriterId::of(&public), 11_286_419_509_640_488_787);
}
