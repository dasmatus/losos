use super::ContentHash;

#[test]
fn it_is_the_hash_sha256sum_prints() {
    let hash = ContentHash::of(b"one");
    let want = "7692c3ad3540bb803c020b3aee66cd8887123234ea0c6e7143c0add73ff431ed";
    assert_eq!(hash.full(), want);
    assert_eq!(hash.short(), "7692c3ad3540bb80");
}
