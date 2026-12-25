use super::Manifest;
use alloc::vec::Vec;

#[test]
fn only_this_format_is_read() {
    let mut manifest = Manifest::new("Budget".into(), Vec::new());
    let read = Manifest::read(&manifest.to_bytes().unwrap()).unwrap();
    assert_eq!(read.name, "Budget");
    manifest.version = 2;
    let refused = Manifest::read(&manifest.to_bytes().unwrap()).unwrap_err();
    assert_eq!(refused, "unsupported .sheets format");
    assert!(Manifest::read(b"{}")
        .unwrap_err()
        .starts_with("bad manifest"));
}
