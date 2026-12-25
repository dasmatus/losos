use super::Frames;
use alloc::vec::Vec;

struct Wire;

impl Wire {
    fn frame(stream: u8, said: &[u8]) -> Vec<u8> {
        let length = u32::try_from(said.len()).unwrap().to_be_bytes();
        [&[stream, 0, 0, 0], length.as_slice(), said].concat()
    }
}

#[test]
fn the_two_streams_stay_apart() {
    let wire = [
        Wire::frame(1, b"Co"),
        Wire::frame(2, b"no KVM\n"),
        Wire::frame(0, b"typed"),
        Wire::frame(1, b""),
        Wire::frame(1, b"de\n"),
    ]
    .concat();
    let read = Frames::parse(&wire);
    assert_eq!(read.stdout, b"Code\n");
    assert_eq!(read.stderr, b"no KVM\n");
}

#[test]
fn a_length_uses_all_four_bytes() {
    let long = "x".repeat(70_000);
    let read = Frames::parse(&Wire::frame(1, long.as_bytes()));
    assert_eq!(read.stdout.len(), long.len());
}

#[test]
fn a_frame_cut_short_gives_what_it_has() {
    let mut wire = Wire::frame(1, b"whole\n");
    wire.extend(&Wire::frame(1, b"half a line")[..12]);
    assert_eq!(Frames::parse(&wire).stdout, b"whole\nhalf");
    wire.truncate(17);
    assert_eq!(Frames::parse(&wire).stdout, b"whole\n");
    assert_eq!(
        Frames::parse(&[1, 0, 0, 0, 255, 255, 255, 255, b'a']).stdout,
        b"a"
    );
}

#[test]
fn what_is_not_a_frame_ends_the_reading() {
    for bad in [
        b"Code: ABCD-EFGH\n".as_slice(),
        &Wire::frame(9, b"Code: ABCD-EFGH\n"),
        &[1, 0, 1, 0, 0, 0, 0, 1, b'a'],
        b"",
    ] {
        let wire = [Wire::frame(1, b"seen\n"), bad.to_vec()].concat();
        let read = Frames::parse(&wire);
        assert_eq!(
            (read.stdout.as_slice(), read.stderr.len()),
            (b"seen\n".as_slice(), 0)
        );
    }
}
