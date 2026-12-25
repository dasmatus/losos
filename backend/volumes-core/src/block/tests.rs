use alloc::vec;

use super::{Block, Version};

#[test]
fn a_new_epoch_is_past_every_commit_of_the_last() {
    let last = Version::start_of(4).next(4).next(4);
    assert!(last.next(5) > last);
    assert_eq!(last.next(5), Version::start_of(5).next(5));
    assert_eq!(last.next(4).0, last.0 + 1);
}

#[test]
fn zeros_carry_no_data() {
    assert_eq!(Block::new(1, Version(1), vec![0; 4096]).data.len(), 0);
    assert_eq!(Block::new(1, Version(1), vec![1; 4096]).data.len(), 4096);
}
