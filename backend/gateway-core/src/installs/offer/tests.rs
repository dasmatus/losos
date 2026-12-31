use super::Discover;

#[test]
fn a_box_answers_only_the_whole_packet() {
    assert!(Discover::is_in(Discover::packet()));
    assert!(!Discover::is_in(b"losos netboot discover v1"));
    assert!(!Discover::is_in(b""));
}
