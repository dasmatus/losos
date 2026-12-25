use super::*;

#[test]
fn an_id_is_whole_and_hex() {
    assert!(CommitId::is_sha1(CommitId::none()));
    assert!(CommitId::is_sha1(&"Ab".repeat(20)));
    assert!(!CommitId::is_sha1(&"ab".repeat(32)));
    assert!(CommitId::is_full(&"ab".repeat(32)));
    assert!(!CommitId::is_full("abc123"));
    assert!(!CommitId::is_full(&"zz".repeat(20)));
}
