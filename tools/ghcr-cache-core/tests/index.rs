use ghcr_cache_core::Index;

struct Hash;

impl Hash {
    fn of(digit: &str) -> String {
        digit.repeat(32)
    }
}

#[test]
fn answers_expire_and_can_be_forgotten() {
    let mut index = Index::new(10);
    index.remember(&Hash::of("a"), "absent", 100, 160);
    assert_eq!(index.find(&Hash::of("a"), 159), Some("absent"));
    assert_eq!(index.find(&Hash::of("a"), 160), None);
    index.forget(&Hash::of("a"));
    assert_eq!(index.find(&Hash::of("a"), 100), None);
}

#[test]
fn a_full_index_gives_up_what_expires_soonest() {
    let mut index = Index::new(4);
    index.remember(&Hash::of("a"), "published", 0, 1000);
    index.remember(&Hash::of("b"), "absent", 0, 300);
    index.remember(&Hash::of("c"), "absent", 0, 300);
    index.remember(&Hash::of("d"), "published", 0, 1000);
    index.remember(&Hash::of("f"), "absent", 0, 300);
    assert_eq!(index.count(|answer| *answer == "published"), 2);
    assert_eq!(index.count(|answer| *answer == "absent"), 1);
    assert!(index.find(&Hash::of("f"), 1).is_some());
}

#[test]
fn only_a_store_hash_is_remembered() {
    let mut index = Index::new(4);
    index.remember("short", "absent", 0, 300);
    assert_eq!(index.count(|_answer| true), 0);
}
