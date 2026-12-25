use super::Tries;
use alloc::vec::Vec;

#[test]
fn each_wait_is_longer_up_to_ten_minutes() {
    let waits: Vec<u64> = (0..9).map(|count| Tries(count).wait().as_secs()).collect();
    assert_eq!(waits, [0, 0, 30, 60, 120, 240, 480, 600, 600]);
}

#[test]
fn a_count_reads_back_and_a_spoiled_one_starts_again() {
    assert_eq!(Tries::read(&Tries(4).counted()), Tries(5));
    assert_eq!(Tries::read("what\n"), Tries(0));
}
