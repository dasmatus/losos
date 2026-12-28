//! Where jobs run, and how they are stopped there.

use crate::dispatch::{Placement, Stop};
use crate::workflow::Planned;
use losos_states::State;
use serde_json::{Map, Value};

/// A planned job with these labels.
fn planned(self_hosted: bool, desktop: Option<&str>) -> Planned {
    Planned::build()
        .name("test".into())
        .matrix(Map::new())
        .payload(Value::Null)
        .timeout_minutes(5)
        .self_hosted(self_hosted)
        .desktop(desktop.map(Into::into))
        .continue_on_error(false)
        .done()
}

#[test]
fn a_placement_is_a_word_in_the_row() {
    for (word, placement) in [
        ("box", Placement::Here),
        ("mesh", Placement::Mesh),
        ("desktop:laptop-7", Placement::Desktop("laptop-7")),
    ] {
        assert_eq!(Placement::read(word), Some(placement));
        assert_eq!(placement.word(), word);
    }
    assert_eq!(Placement::Desktop("Laptop-7").word(), "desktop:laptop-7");
    assert_eq!(Placement::read(""), None);
    assert_eq!(Placement::read("desktop"), None);
    assert!(Placement::Here.reports_here());
    assert!(Placement::Desktop("a").reports_here());
    assert!(!Placement::Mesh.reports_here());
}

#[test]
fn only_a_job_free_to_leave_goes_to_the_mesh() {
    assert_eq!(Placement::fixed(&planned(false, None), false), None);
    let home = Some(Placement::Here);
    assert_eq!(Placement::fixed(&planned(true, None), false), home);
    assert_eq!(Placement::fixed(&planned(false, None), true), home);
    assert_eq!(
        Placement::fixed(&planned(false, Some("Laptop-7")), true),
        Some(Placement::Desktop("Laptop-7"))
    );
}

#[test]
fn a_waiting_job_says_for_whom() {
    assert_eq!(Placement::Mesh.waiting(false), None);
    assert_eq!(
        Placement::Desktop("Laptop-7").waiting(false).unwrap(),
        "Waiting for the LosOS Desktop computer Laptop-7.\n"
    );
    assert_eq!(
        Placement::Here.waiting(true).unwrap(),
        "Waiting for this box's runner (runs-on: self-hosted).\n"
    );
    assert_eq!(
        Placement::Here.waiting(false).unwrap(),
        "Waiting for this box's runner.\n"
    );
}

#[test]
fn a_job_stops_where_it_is() {
    assert_eq!(Stop::of("box", State::Running), Stop::Ask);
    assert_eq!(Stop::of("desktop:a", State::Running), Stop::Ask);
    assert_eq!(Stop::of("box", State::Queued), Stop::End);
    assert_eq!(Stop::of("desktop:a", State::Queued), Stop::End);
    assert_eq!(Stop::of("mesh", State::Queued), Stop::Edge);
    assert_eq!(Stop::of("mesh", State::Running), Stop::Edge);
    assert_eq!(Stop::of("", State::Running), Stop::End);
}
