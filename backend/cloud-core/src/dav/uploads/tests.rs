use super::*;

#[test]
fn a_chunk_is_one_plain_name() {
    assert_eq!(UploadAsk::of("PUT", "t/1"), UploadAsk::Chunk("1"));
    assert_eq!(UploadAsk::of("PUT", "t/.file"), UploadAsk::Refused);
    assert_eq!(UploadAsk::of("PUT", "t/a/b"), UploadAsk::Refused);
    assert_eq!(UploadAsk::of("PUT", "t"), UploadAsk::Refused);
    assert_eq!(UploadAsk::of("MOVE", "t/.file"), UploadAsk::Finish);
    assert_eq!(UploadAsk::transfer("t/1"), Some("t"));
    assert_eq!(UploadAsk::transfer("/1"), None);
}
