//! The key a box is known by.

use crate::common::Cert;
use losos::computer::Pinned;

#[test]
fn the_pinned_key_is_the_certificate_s_own() {
    let cert = Cert::new();
    assert_eq!(
        Pinned::subject_public_key_info(cert.der()),
        Some(&cert.spki()[..])
    );
    let pin = Pinned::pinned_public_key(cert.der()).unwrap();
    assert!(
        pin.starts_with("sha256//") && pin.len() == "sha256//".len() + 44,
        "{pin}"
    );
    assert_eq!(Pinned::subject_public_key_info(b"\x30\x03\x02\x01"), None);
}
