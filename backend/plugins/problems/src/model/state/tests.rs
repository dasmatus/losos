use super::*;
use crate::found::Found;
use crate::model::FAILURE_RESULT;
use alloc::{format, vec};
use serde_json::{json, Value};

/// A box whose switch to a new system fails.
struct Switching;

impl Switching {
    fn rebuild() -> &'static str {
        "losos-rebuild-20270102114009-1961-0.service"
    }

    fn failed(unit: &str, at: u64) -> Value {
        json!({ "_PID": "1", "MESSAGE_ID": FAILURE_RESULT, "UNIT": unit,
                "UNIT_RESULT": "exit-code", "INVOCATION_ID": "0f".repeat(16),
                "__REALTIME_TIMESTAMP": format!("{at}000000") })
    }

    fn events(units: &[&str], at: u64) -> Vec<Event> {
        let entries: Vec<Value> = units.iter().map(|u| Self::failed(u, at)).collect();
        Found::among(&entries).distinct().without(None)
    }

    fn calls(_: &Stopped) -> Vec<String> {
        vec!["losos-calls.service".to_owned()]
    }

    fn units(state: &State) -> Vec<&str> {
        let kept = state.problems().iter();
        kept.filter_map(|k| k.unit.as_deref()).collect()
    }
}

#[test]
fn a_service_that_stops_a_rebuild_is_one_problem() {
    let mut state = State::default();
    let events = Switching::events(
        &[
            "losos-calls.service",
            "nixos-rebuild-switch-to-configuration.service",
            Switching::rebuild(),
        ],
        100,
    );
    assert_eq!(state.record_all(&events, Switching::calls).len(), 1);
    assert_eq!(Switching::units(&state), ["losos-calls.service"]);
    let run = state.problems()[0].stopped().clone().unwrap();
    assert_eq!(run.unit(), Switching::rebuild());
    assert_eq!(*run.invocation(), "0f".repeat(16));
}

#[test]
fn a_rebuild_that_ends_scans_later_still_joins_its_service() {
    let mut state = State::default();
    let calls = Switching::events(&["losos-calls.service"], 100);
    state.record_all(&calls, Switching::calls);
    state.problems[0].dismissed_at_count = Some(1);
    let rebuild = Switching::events(&[Switching::rebuild()], 300);
    let new = state.record_all(&rebuild, Switching::calls);
    assert_eq!(new, Vec::<String>::new());
    assert_eq!(Switching::units(&state), ["losos-calls.service"]);
    // It stopped something again, so it is back on the list, seen once.
    assert!(!state.problems()[0].dismissed());
    assert_eq!(state.problems()[0].count(), 1);
}

#[test]
fn a_rebuild_with_a_reason_of_its_own_stays_a_problem() {
    let mut state = State::default();
    let both = ["losos-calls.service", Switching::rebuild()];
    let events = Switching::events(&both, 100);
    assert_eq!(state.record_all(&events, |_| Vec::new()).len(), 2);
    assert_eq!(Switching::units(&state), both);
    // Nor is it lost when the service it names is not on the list.
    let mut state = State::default();
    let events = Switching::events(&["nixos-upgrade.service"], 100);
    assert_eq!(state.record_all(&events, Switching::calls).len(), 1);
}
