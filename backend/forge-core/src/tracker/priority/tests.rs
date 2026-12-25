use super::*;
use alloc::string::ToString;
use alloc::vec;

#[test]
fn priorities_sort_urgent_first_none_last() {
    let mut ps = vec![0, 4, 1, 3, 2];
    ps.sort_by_key(|p| Priority::rank(*p));
    assert_eq!(ps, vec![1, 2, 3, 4, 0]);
}

#[test]
fn a_priority_has_a_word_and_a_range() {
    let words: vec::Vec<_> = (0..=4).map(Priority::name).collect();
    assert_eq!(words, ["none", "urgent", "high", "medium", "low"]);
    assert_eq!(Priority::check(4), Ok(()));
    assert_eq!(
        Priority::check(5).unwrap_err().to_string(),
        "a priority is 0 to 4"
    );
}
