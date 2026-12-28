use super::*;

#[test]
fn video_is_ivf_and_audio_is_length_prefixed() {
    let dir = std::env::temp_dir().join(format!("losos-tap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut tap = Tap::new(dir.clone()).unwrap();
    tap.record(3, "1", Kind::Video, 9000, b"frame-one");
    tap.record(3, "1", Kind::Video, 12000, b"two");
    tap.record(3, "0", Kind::Audio, 960, b"opus");

    let v = std::fs::read(dir.join("video-p3-1.ivf")).unwrap();
    assert_eq!(&v[0..4], b"DKIF");
    assert_eq!(&v[8..12], b"VP80");
    assert_eq!(v.len(), 32 + 12 + 9 + 12 + 3);
    assert_eq!(u32::from_le_bytes(v[32..36].try_into().unwrap()), 9);
    assert_eq!(u64::from_le_bytes(v[36..44].try_into().unwrap()), 9000);
    assert_eq!(&v[44..53], b"frame-one");

    let a = std::fs::read(dir.join("audio-p3-0.bin")).unwrap();
    assert_eq!(a, [4, 0, 0, 0, b'o', b'p', b'u', b's']);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stream_stops_at_its_cap_and_names_stay_in_the_dir() {
    let dir = std::env::temp_dir().join(format!("losos-tap-cap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut tap = Tap::new(dir.clone()).unwrap();
    for i in 0..Caps::frames_per_stream() + 10 {
        tap.record(1, "../x", Kind::Audio, u64::from(i), b"a");
    }
    let a = std::fs::read(dir.join("audio-p1-x.bin")).unwrap();
    assert_eq!(
        u32::try_from(a.len()).unwrap(),
        Caps::frames_per_stream() * 5
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
