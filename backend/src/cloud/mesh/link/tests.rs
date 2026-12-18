use super::*;

#[test]
fn document_frames_round_trip() {
    let f = encode_doc_frame("abc/12", &[1, 2, 3]);
    assert_eq!(decode_doc_frame(&f), Some(("abc/12", &[1u8, 2, 3][..])));
    assert_eq!(decode_doc_frame(&[5, b'a']), None);
    assert_eq!(decode_doc_frame(&[]), None);
}
