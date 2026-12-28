use super::*;

#[test]
fn pkt_lines_carry_their_own_length() {
    assert_eq!(
        PktLine::of("# service=git-upload-pack\n"),
        b"001e# service=git-upload-pack\n".to_vec()
    );
    assert_eq!(PktLine::of(""), b"0004".to_vec());
}

#[test]
fn packets_are_read_back_until_the_bytes_run_out() {
    let mut bytes = PktLine::of("one");
    bytes.extend(PktLine::flush());
    bytes.extend(PktLine::of(""));
    bytes.extend(b"0009cut");
    let mut packets = Packets::of(&bytes);
    assert_eq!(packets.read(), Some(Packet::Line(b"one")));
    assert_eq!(packets.read(), Some(Packet::Flush));
    assert_eq!(packets.read(), Some(Packet::Line(b"")));
    assert_eq!(packets.read(), None);
    assert_eq!(Packets::of(b"0003").read(), None);
    assert_eq!(Packets::of(b"zzzz").read(), None);
    assert_eq!(Packets::of(b"00").read(), None);
}
