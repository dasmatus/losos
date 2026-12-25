//! Which orders are watched for their volume.

use super::super::*;
use super::probe_volumes;

#[test]
fn only_live_held_storage_orders_are_watched_for_their_volume() {
    let mut lapsed = storage("lapsed", "s", 1_000);
    lapsed.set_expires_at(Some(paid_amount() + 1));
    let mut no_volume = storage("novolume", "s", 1_000);
    no_volume.set_storage(None);
    let mut refunded = storage("refunded", "s", 1_000);
    if let Some(e) = refunded.escrow_mut().as_mut() {
        e.set_step(EscrowStep::Refund);
    }
    let mut state = state_of(vec![
        storage("live", "s", 1_000),
        lapsed,
        no_volume,
        refunded,
        order("compute", "s", 1_000),
    ]);
    probe_volumes(
        &mut state,
        paid_amount() + 600,
        paid_amount() + 2 * day() + 600,
        600,
        false,
    );
    // Only the held, live, bound storage order ever owes its buyer
    // anything for a silent volume; the lapsed one, the one with no
    // claim yet, the already-refunded one and a compute order are not
    // watched.
    let refunded_ids: Vec<String> =
        Refunds::refund_volume_down(&mut state, paid_amount() + 2 * day() + 600, day())
            .into_iter()
            .map(|(id, _)| id)
            .collect();
    assert_eq!(refunded_ids, vec!["live".to_string()]);
    // The watch drops with the order's life: nothing is kept for the
    // lapsed order.
    assert!(state.volume_presence().contains_key("live"));
    assert!(!state.volume_presence().contains_key("lapsed"));
}
