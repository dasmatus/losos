//! Two boxes with one name: who sees it, and when a new one is drawn.

use super::super::{HostName, Rename, Sighting, Verdict};
use crate::model::{Rebuild, RebuildState, State};
use crate::overrides::Overrides;
use alloc::string::{String, ToString};

fn lan(running: &str, published: &str) -> Sighting {
    Sighting::build()
        .running(running.to_string())
        .published(Some(published.to_string()))
        .refused(None)
        .done()
}

fn verdict(written: &str, running: &str, state: &State, now: u64) -> Verdict {
    let overrides = HostName(written.to_string()).write_into(Overrides::shipped());
    let seen = lan(running, &(running.to_string() + "2"));
    Verdict::decide(&seen, state, &overrides, now)
}

#[test]
fn a_clash_is_a_suffixed_lan_name_or_a_refused_edge_name() {
    assert!(!lan("calm-losos", "calm-losos").clashes());
    assert!(!lan("calm-losos", "").clashes());
    assert!(lan("calm-losos", "calm-losos3").clashes());
    let edge = |refused: &str| {
        Sighting::build()
            .running("calm-losos".to_string())
            .published(None)
            .refused(Some(refused.to_string()))
            .done()
    };
    assert!(edge("calm-losos.losos.cfd").clashes());
    assert!(edge("calm-losos").clashes());
    assert!(!edge("calm-losos-two.losos.cfd").clashes());
    assert!(!edge("kitchen.losos.cfd").clashes());
}

#[test]
fn files_are_read_trimmed_and_a_blank_refusal_is_none() {
    let seen = Sighting::read(Some("calm-losos\n"), None, Some(" calm-losos.losos.cfd\n"));
    assert_eq!(*seen.running(), "calm-losos");
    assert_eq!(seen.refused().as_deref(), Some("calm-losos.losos.cfd"));
    assert_eq!(Sighting::read(None, None, Some(" \n")), Sighting::default());
    assert_eq!(Sighting::read(None, None, None), Sighting::default());
}

#[test]
fn a_picked_name_that_clashes_is_given_up_at_most_once_a_day() {
    let calm = HostName("calm-losos".to_string());
    let mut state = State::default();
    let at = |state: &State, now| verdict("calm-losos", "calm-losos", state, now);
    assert_eq!(at(&state, 100_000), Verdict::Redraw(calm.clone()));
    state.set_host_name_redrawn_at(Some(100_000));
    assert_eq!(at(&state, 90_000), Verdict::TooSoon(calm.clone()));
    assert_eq!(at(&state, 186_399), Verdict::TooSoon(calm.clone()));
    assert_eq!(at(&state, 186_400), Verdict::Redraw(calm));
}

#[test]
fn a_chosen_stock_typed_pending_or_unclashing_name_is_kept() {
    let chosen = State::default().with_host_name_chosen(true);
    assert_eq!(
        verdict("calm-losos", "calm-losos", &chosen, 0),
        Verdict::Keep
    );
    let state = State::default();
    for (written, running) in [
        ("losos", "losos"),
        ("kitchen", "kitchen"),
        ("quiet-losos", "calm-losos"),
    ] {
        assert_eq!(verdict(written, running, &state, 0), Verdict::Keep);
    }
    let overrides = HostName("calm-losos".to_string()).write_into(Overrides::shipped());
    let alone = lan("calm-losos", "calm-losos");
    assert_eq!(
        Verdict::decide(&alone, &state, &overrides, 0),
        Verdict::Keep
    );
}

#[test]
fn a_box_that_is_rebuilding_keeps_its_name_until_it_is_done() {
    let calm = HostName("calm-losos".to_string());
    for (rebuild, expected) in [
        (RebuildState::Building, Verdict::Keep),
        (RebuildState::Failed, Verdict::Redraw(calm)),
    ] {
        let state = State::default().with_rebuild(Some(
            Rebuild::build()
                .job("1".to_string())
                .state(rebuild)
                .progress(0)
                .message(String::new())
                .done(),
        ));
        assert_eq!(verdict("calm-losos", "calm-losos", &state, 0), expected);
    }
}

#[test]
fn a_rename_names_both_boxes_to_the_owner() {
    let calm = HostName("calm-losos".to_string());
    let drawn = Rename::draw(calm.clone(), 7);
    assert_eq!(*drawn.to(), calm.pick_besides(7));
    let rename = Rename::new(calm, HostName("quiet-losos".to_string()));
    assert_eq!(
        rename.message(),
        "another box holds calm-losos: this box is now quiet-losos (quiet-losos.local), rebuild started"
    );
}
