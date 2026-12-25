use super::Channel;

#[test]
fn frames_cross_once_and_in_order() {
    let (s, d) = ([1u8; 32], [2u8; 32]);
    let mut a = Channel::new(&s, &d, true).expect("a");
    let mut b = Channel::new(&s, &d, false).expect("b");
    let one = a.seal(b"one").expect("seal");
    let two = a.seal(b"two").expect("seal");
    assert!(b.open(&two).is_err(), "out of order");
    assert_eq!(b.open(&one).expect("open"), b"one");
    assert!(b.open(&one).is_err(), "replayed");
    assert_eq!(b.open(&two).expect("open"), b"two");
    let back = b.seal(b"back").expect("seal");
    assert!(b.open(&back).is_err(), "reflected");
    assert_eq!(a.open(&back).expect("open"), b"back");
}

#[test]
fn another_transcript_gives_other_keys() {
    let mut a = Channel::new(&[1; 32], &[2; 32], true).expect("a");
    let mut b = Channel::new(&[1; 32], &[3; 32], false).expect("b");
    assert!(b.open(&a.seal(b"x").expect("seal")).is_err());
}
