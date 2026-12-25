use super::*;

#[test]
fn ring_fills_every_byte_and_twice_differently() {
    let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
    Ring.fill(&mut a).unwrap();
    Ring.fill(&mut b).unwrap();
    assert_ne!(a, b);
    let value = Format::Hex32.make(&Ring).unwrap();
    assert_eq!(value.len(), 64);
    assert!(value.iter().all(u8::is_ascii_hexdigit));
}
