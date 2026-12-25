use alloc::vec;

use super::Pem;

#[test]
fn a_changed_certificate_changes_the_digest() {
    let cert = Pem {
        name: "a.losos.cfd".into(),
        chain: vec![1, 2],
        key: vec![3],
    };
    let moved = Pem {
        chain: vec![1],
        key: vec![2, 3],
        ..cert.clone()
    };
    let one = core::slice::from_ref(&cert);
    assert_ne!(Pem::digest(one), Pem::digest(&[moved]));
    assert_ne!(Pem::digest(one), Pem::digest(&[cert.clone(), cert.clone()]));
}

#[test]
fn only_an_oversized_file_is_refused() {
    let fits = |chain, key| Pem::check_size(&vec![0; chain], &vec![0; key]).is_ok();
    assert!(fits(64 * 1024, 16 * 1024));
    assert!(!fits(64 * 1024 + 1, 0));
    assert!(!fits(0, 16 * 1024 + 1));
}
