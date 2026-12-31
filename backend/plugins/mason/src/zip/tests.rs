use super::*;
use miniz_oxide::deflate::compress_to_vec;

/// An archive of one file whose first header leaves its size out, as the
/// archives of Mason's releases do.
fn archive(name: &str, text: &[u8]) -> Vec<u8> {
    let packed = compress_to_vec(text, 6);
    let size = u32::try_from(packed.len()).unwrap().to_le_bytes();
    let length = u16::try_from(name.len()).unwrap().to_le_bytes();
    let mut whole = b"PK\x03\x04".to_vec();
    whole.extend([0; 22]);
    whole.extend(length);
    whole.extend([0; 2]);
    whole.extend(name.as_bytes());
    whole.extend(&packed);
    let list = u32::try_from(whole.len()).unwrap().to_le_bytes();
    whole.extend(b"PK\x01\x02");
    whole.extend([0; 6]);
    whole.extend([8, 0]);
    whole.extend([0; 8]);
    whole.extend(size);
    whole.extend([0; 4]);
    whole.extend(length);
    whole.extend([0; 16]);
    whole.extend(name.as_bytes());
    whole.extend(b"PK\x05\x06");
    whole.extend([0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0]);
    whole.extend(list);
    whole.extend([0; 2]);
    whole
}

#[test]
fn the_named_file_is_unpacked() {
    let whole = archive("registry.json", b"[1, 2, 3]");
    assert_eq!(Zip::file(&whole, "registry.json").unwrap(), b"[1, 2, 3]");
    assert_eq!(Zip::file(&whole, "other.json"), None);
}

#[test]
fn a_cut_archive_is_refused() {
    let whole = archive("registry.json", b"[1, 2, 3]");
    for end in 0..whole.len() - 2 {
        assert_eq!(Zip::file(&whole[..end], "registry.json"), None, "{end}");
    }
}
