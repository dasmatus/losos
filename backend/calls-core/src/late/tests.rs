use super::*;

#[test]
fn old_video_and_sound_are_passed_over() {
    let old = Late::after() + Duration::from_millis(1);
    // Opus, VP8, and VP8 with the marker of a frame's last packet.
    for packet in [[128, 111], [144, 96], [144, 224]] {
        assert!(Late::missed(&packet, old), "{packet:?}");
        assert!(!Late::missed(&packet, Late::after()), "{packet:?}");
    }
}

#[test]
fn everything_else_is_read_however_old() {
    let old = Duration::from_mins(1);
    // A connection check, its answer, a handshake, two reports, and scraps.
    let kept: [&[u8]; 7] = [
        &[0, 1],
        &[1, 1],
        &[22, 254],
        &[128, 200],
        &[143, 205],
        &[128],
        &[],
    ];
    for packet in kept {
        assert!(!Late::missed(packet, old), "{packet:?}");
    }
}
