use super::state::{Balance, Tap};
use super::{cap, split, tap_fee, Address, MAX_ACCRUAL};

/// The bytes the edge's client decodes in its own tests
/// (`edge/registrar/src/solana_escrow.rs`): change both together.
fn balance_fixture() -> &'static str {
    "03fefd0001010101010101010101010101010101010101010101010101010101010101010202020202020202020202020202020202020202020202020202020202020202c0cf6a000000000000754c6b00000000"
}

fn tap_closed_fixture() -> &'static str {
    "04ff0100010101010101010101010101010101010101010101010101010101010101010102020202020202020202020202020202020202020202020202020202020202020303030303030303030303030303030303030303030303030303030303030303040404040404040404040404040404040404040404040404040404040404040440420f000000000000d2496b0000000010e0496b000000009001"
}

fn tap_open_fixture() -> &'static str {
    "04ff0000010101010101010101010101010101010101010101010101010101010101010102020202020202020202020202020202020202020202020202020202020202020303030303030303030303030303030303030303030303030303030303030303040404040404040404040404040404040404040404040404040404040404040440420f000000000000d2496b0000000000000000000000009001"
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn the_layouts_the_edge_reads_are_pinned() {
    let balance = Balance::build()
        .bump(254)
        .vault_bump(253)
        .config(Address::new_from_array([1; 32]))
        .buyer(Address::new_from_array([2; 32]))
        .asked(7_000_000)
        .not_before(1_800_172_800)
        .done();
    let mut data = [0u8; Balance::LEN];
    balance.write(&mut data);
    assert_eq!(data.to_vec(), hex(balance_fixture()));
    assert_eq!(Balance::read(&data), Some(balance));

    let closed = Tap::build()
        .bump(255)
        .config(Address::new_from_array([1; 32]))
        .buyer(Address::new_from_array([2; 32]))
        .seller(Address::new_from_array([3; 32]))
        .id([4; 32])
        .rate(1_000_000)
        .settled_at(1_800_000_000)
        .closed_at(Some(1_800_003_600))
        .fee_bps(400)
        .done();
    let mut data = [0u8; Tap::len()];
    closed.write(&mut data);
    assert_eq!(data.to_vec(), hex(tap_closed_fixture()));
    assert_eq!(Tap::read(&data), Some(closed));
    let open = closed.with_closed_at(None);
    open.write(&mut data);
    assert_eq!(data.to_vec(), hex(tap_open_fixture()));
    assert_eq!(Tap::read(&data), Some(open));
    // A closed flag other than 0 or 1 is not a tap.
    data[2] = 2;
    assert_eq!(Tap::read(&data), None);
}

#[test]
fn a_tap_bills_at_most_its_rate_for_at_most_a_week() {
    assert_eq!(cap(3_600, 1), 1);
    assert_eq!(cap(1_000_000, 90 * 60), 1_500_000);
    // Rounded down.
    assert_eq!(cap(1, 3_599), 0);
    assert_eq!(cap(7, 1_800), 3);
    // A week at most, and never for time that has not passed.
    assert_eq!(cap(1_000, 30 * 24 * 3600), cap(1_000, MAX_ACCRUAL));
    assert_eq!(cap(1_000, -5), 0);
    // The largest rate for the longest time still fits.
    assert_eq!(cap(u64::MAX, MAX_ACCRUAL), u128::from(u64::MAX) * 7 * 24);
    assert_eq!(tap_fee(999, 400), 39);
    assert_eq!(tap_fee(24, 400), 0);
    assert_eq!(tap_fee(u64::MAX, 5000), u64::MAX / 2);
}

#[test]
fn a_split_scales_the_fee_with_what_the_seller_keeps() {
    // The registrar's own example: 2000 cents with a 400 fee, 1401 back.
    let (fee, seller) = split(20_000_000, 4_000_000, 14_010_000);
    assert_eq!(fee, 1_198_000);
    assert_eq!(seller, 4_792_000);
    assert_eq!(14_010_000 + fee + seller, 20_000_000);
    // Rounded down, never above the whole fee.
    assert_eq!(split(3, 1, 1), (0, 2));
    assert_eq!(split(u64::MAX, u64::MAX / 2, 1).0, u64::MAX / 2 - 1);
}
