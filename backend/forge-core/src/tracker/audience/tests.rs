use super::Audience;
use alloc::vec;

#[test]
fn everyone_hears_once_but_the_one_who_did_it() {
    assert_eq!(
        Audience::followers(vec![1, 2, 3], &[3, 4, 1], Some(1)),
        [2, 3, 4]
    );
    assert_eq!(Audience::followers(vec![1, 2], &[], None), [1, 2]);
}

#[test]
fn the_mentioned_do_not_hear_of_the_comment_too() {
    assert_eq!(Audience::of_comment(vec![1, 2, 3], &[2], Some(1)), [3]);
    assert!(Audience::hears_mention(2, Some(1), Some(3)));
    assert!(!Audience::hears_mention(3, Some(1), Some(3)));
    assert!(!Audience::hears_mention(1, Some(1), None));
}
