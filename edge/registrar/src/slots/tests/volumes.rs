mod watched;

use super::*;

/// Probe every pass from `from` to `to` with all volumes `up`.
fn probe_volumes(state: &mut MarketState, from: u64, to: u64, step: u64, up: bool) {
    let mut t = from;
    while t <= to {
        let ids: BTreeMap<String, bool> =
            state.orders().keys().map(|id| (id.clone(), up)).collect();
        observe_volumes(state, &ids, t, true, 600);
        t += step;
    }
}

#[test]
fn a_volume_that_stops_answering_refunds_its_buyer() {
    let mut state = state_of(vec![storage("a", "s", 1_000)]);
    // The first pass counts nothing: there is no earlier pass to measure
    // from, whatever the probe found.
    let mut ids = BTreeMap::new();
    ids.insert("a".to_string(), false);
    assert!(!observe_volumes(&mut state, &ids, paid_amount() + day(), true, 600).turned);
    assert_eq!(
        Refunds::refund_volume_down(&mut state, paid_amount() + day(), day()),
        vec![]
    );

    // Silent for a day in a row: the slot ends, the buyer gets back the
    // share not delivered.
    probe_volumes(
        &mut state,
        paid_amount() + day() + 600,
        paid_amount() + 2 * day(),
        600,
        false,
    );
    let (id, refund) = Refunds::refund_volume_down(&mut state, paid_amount() + 2 * day(), day())
        .into_iter()
        .next()
        .unwrap();
    assert_eq!(id, "a");
    assert!(refund > 0 && refund < 1_000, "{refund}");
    let o = &state.orders()["a"];
    assert_eq!(step_of(o), Some(EscrowStep::Split));
    assert_eq!(
        o.escrow().as_ref().unwrap().reason(),
        Some(RefundReason::VolumeDown)
    );
    assert_eq!(o.escrow().as_ref().unwrap().refund(), Some(refund));
}

#[test]
fn a_volume_silent_through_its_whole_slot_refunds_everything() {
    let mut state = state_of(vec![storage("a", "s", 1_000)]);
    // Silent from the first pass of the slot to the end of the limit and
    // past it, twice over.
    probe_volumes(
        &mut state,
        paid_amount() + 600,
        paid_amount() + 2 * day() + 600,
        600,
        false,
    );
    assert_eq!(
        Refunds::refund_volume_down(&mut state, paid_amount() + 2 * day() + 600, day())[0].1,
        1_000,
    );
    let o = &state.orders()["a"];
    assert_eq!(step_of(o), Some(EscrowStep::Refund));
    assert_eq!(
        o.escrow().as_ref().unwrap().reason(),
        Some(RefundReason::VolumeDown)
    );
    // The slot is over, so the units return to the listing.
    assert!(!running(o, paid_amount() + 2 * day() + 600));
}

#[test]
fn a_volume_that_answers_is_never_refunded_for_it() {
    let mut state = state_of(vec![storage("a", "s", 1_000)]);
    let mut ids = BTreeMap::new();
    ids.insert("a".to_string(), false);
    // Silent for 23 hours...
    probe_volumes(
        &mut state,
        paid_amount() + 600,
        paid_amount() + 23 * 60 * 60,
        600,
        false,
    );
    // ...answering...
    let mut up = BTreeMap::new();
    up.insert("a".to_string(), true);
    assert!(
        observe_volumes(
            &mut state,
            &up,
            paid_amount() + 23 * 60 * 60 + 600,
            true,
            2 * day()
        )
        .turned
    );
    // ...and silent again: the reset keeps both counts under the limit.
    probe_volumes(
        &mut state,
        paid_amount() + 23 * 60 * 60 + 1200,
        paid_amount() + 46 * 60 * 60,
        600,
        false,
    );
    assert_eq!(
        Refunds::refund_volume_down(&mut state, paid_amount() + 46 * 60 * 60, day()),
        vec![],
        "23h under the limit in a row, 46h under twice it in all"
    );
    assert_eq!(step_of(&state.orders()["a"]), Some(EscrowStep::Held));
}

#[test]
fn a_probe_the_edge_could_not_make_counts_nothing() {
    let mut state = state_of(vec![storage("a", "s", 1_000)]);
    // The edge's own tunnel was down (can_tell=false): no offline time,
    // however long the edge was blind.
    let mut ids = BTreeMap::new();
    ids.insert("a".to_string(), false);
    observe_volumes(&mut state, &ids, paid_amount() + 600, false, 600);
    observe_volumes(&mut state, &ids, paid_amount() + 3 * day(), false, 600);
    assert_eq!(
        Refunds::refund_volume_down(&mut state, paid_amount() + 3 * day(), day()),
        vec![]
    );
    // A pass that comes long after the last one (the edge was down)
    // counts nothing either.
    observe_volumes(&mut state, &ids, paid_amount() + 600, true, 600);
    observe_volumes(&mut state, &ids, paid_amount() + 3 * day(), true, 600);
    assert_eq!(
        Refunds::refund_volume_down(&mut state, paid_amount() + 3 * day(), day()),
        vec![]
    );
}

#[test]
fn a_server_that_never_answered_is_not_watched() {
    let mut starting = storage("a", "s", 1_000);
    starting.storage_mut().as_mut().unwrap().set_answered(false);
    let mut state = state_of(vec![starting]);
    // It may still be starting: silence accrues nothing, and the order
    // is paid back whole as undelivered instead.
    let mut ids = BTreeMap::new();
    ids.insert("a".to_string(), false);
    probe_volumes(
        &mut state,
        paid_amount() + 600,
        paid_amount() + 3 * day(),
        600,
        false,
    );
    assert_eq!(
        Refunds::refund_volume_down(&mut state, paid_amount() + 3 * day(), day()),
        vec![]
    );
    assert!(state.volume_presence().is_empty());
}
