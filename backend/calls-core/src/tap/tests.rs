//! The bytes and names of a tap's files.

use super::*;

#[test]
fn video_has_the_ivf_header_and_audio_none() {
    let head = Kind::Video.header();
    assert_eq!(head.len(), 32);
    assert_eq!((&head[0..4], &head[8..12]), (&b"DKIF"[..], &b"VP80"[..]));
    assert_eq!(Kind::Audio.header(), [] as [u8; 0]);
}

#[test]
fn a_frame_follows_its_length_and_a_video_frame_its_time() {
    assert_eq!(Kind::Audio.before(9000, b"opus"), [4, 0, 0, 0]);
    let front = [3, 0, 0, 0, 0x28, 0x23, 0, 0, 0, 0, 0, 0];
    assert_eq!(Kind::Video.before(9000, b"two"), front);
}

#[test]
fn a_name_stays_in_its_folder() {
    assert_eq!(Kind::Audio.file_name(1, "../x"), "audio-p1-x.bin");
    assert_eq!(Kind::Video.file_name(3, "1"), "video-p3-1.ivf");
}
