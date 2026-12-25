use super::*;
use alloc::vec;

#[test]
fn only_the_start_is_kept() {
    let mut kept = Kept::default();
    kept.add(b"0000");
    kept.add(&vec![7; Limit::Preamble.bytes() - 5]);
    kept.add(b"ab");
    kept.add(b"cd");
    assert_eq!(kept.bytes().len(), Limit::Preamble.bytes());
    assert!(kept.bytes().starts_with(b"0000"));
    assert!(kept.bytes().ends_with(&[7, b'a']));
}
