use super::Holds;

#[test]
fn a_hold_counts_for_its_wallet_until_it_is_dropped() {
    let holds = Holds::default();
    let first = holds.take("m1", "base", "0xa", 7);
    let second = holds.take("m2", "base", "0xa", 5);
    let other = holds.take("m3", "base", "0xb", 100);
    assert_eq!(holds.held("base", "0xa"), 12);
    assert_eq!(holds.held("solana", "0xa"), 0);
    drop(first);
    assert_eq!(holds.held("base", "0xa"), 5);
    drop((second, other));
    assert_eq!(holds.held("base", "0xa"), 0);
    assert_eq!(holds.held("base", "0xb"), 0);
}
