use super::Packing;

#[test]
fn packing_is_told_from_the_first_bytes() {
    assert_eq!(Packing::of(b"\xfd7zXZ\0"), Packing::Xz);
    assert_eq!(Packing::of(&[0x1f, 0x8b, 8, 0, 0, 0]), Packing::Gzip);
    assert_eq!(Packing::of(b"QFI\xfb\0\0"), Packing::None);
    assert_eq!(Packing::of(b""), Packing::None);
}
