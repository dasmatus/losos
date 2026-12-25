use super::*;
use crate::model::{State, FAILURE_RESULT, PROCESS_EXIT};
use alloc::{format, vec::Vec};
use serde_json::json;

/// Journal entries as systemd writes them.
struct Journal;

impl Journal {
    fn exit(unit: &str, status: &str, at: u64) -> Value {
        json!({ "_PID": "1", "MESSAGE_ID": PROCESS_EXIT, "UNIT": unit, "EXIT_CODE": "dumped",
                "EXIT_STATUS": status, "__REALTIME_TIMESTAMP": format!("{at}000000") })
    }

    fn result(unit: &str, result: &str, at: u64) -> Value {
        json!({ "_PID": "1", "MESSAGE_ID": FAILURE_RESULT, "UNIT": unit, "UNIT_RESULT": result,
                "__REALTIME_TIMESTAMP": format!("{at}000000") })
    }

    fn segfault(at: u64) -> Value {
        json!({ "_TRANSPORT": "kernel", "MESSAGE": "x[1]: segfault at 0",
                "__REALTIME_TIMESTAMP": format!("{at}000000") })
    }

    /// Both lines for each unit systemd ended for not reporting in.
    fn hung(units: &[&str], at: u64) -> Vec<Value> {
        units
            .iter()
            .flat_map(|unit| {
                [
                    Journal::exit(unit, "6", at),
                    Journal::result(unit, "watchdog", at),
                ]
            })
            .collect()
    }
}

#[test]
fn echoes_of_one_crash_are_one_problem() {
    let out = Found::among(&[
        Journal::segfault(99),
        Journal::exit("x.service", "11", 100),
        Journal::result("x.service", "core-dump", 100),
    ])
    .distinct()
    .without(None);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].problem().kind(), Kind::Crashed);
    assert!(out[0].problem().unit().is_some());
    assert_eq!(
        Found::among(&[Journal::segfault(500)])
            .distinct()
            .without(None)
            .len(),
        1
    );
}

#[test]
fn a_hung_service_is_hung_and_not_crashed() {
    let mut entries = Journal::hung(&["x.service"], 100);
    entries.push(Journal::exit("y.service", "6", 100));
    let out = Found::among(&entries).distinct().without(None);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].problem().result().as_deref(), Some("watchdog"));
    // An abort of its own is still a crash.
    assert_eq!(out[1].problem().unit().as_deref(), Some("y.service"));
    assert_eq!(out[1].problem().kind(), Kind::Crashed);
}

#[test]
fn what_a_pause_ended_is_one_problem() {
    let stall = Stall::between(1000, 1210);
    let mut entries = Journal::hung(&["systemd-udevd.service", "systemd-oomd.service"], 1211);
    entries.extend(Journal::hung(&["later.service"], 1400));
    entries.push(Journal::exit("z.service", "11", 1211));
    let out = Found::among(&entries).distinct().without(stall);
    let kinds: Vec<Kind> = out.iter().map(|e| e.problem().kind()).collect();
    assert_eq!(kinds, [Kind::Failed, Kind::Crashed, Kind::StoodStill]);
    assert_eq!(out[0].problem().unit().as_deref(), Some("later.service"));

    // A service the next scan finds ended by the same pause adds nothing;
    // another pause counts.
    let mut state = State::default();
    assert_eq!(state.record(&out[2..]).len(), 1);
    let again = Found::among(&Journal::hung(&["systemd-logind.service"], 1215));
    state.record(&again.distinct().without(stall));
    assert_eq!(state.problems()[0].count(), 1);
    let next = Found::among(&Journal::hung(&["systemd-oomd.service"], 9210));
    state.record(&next.distinct().without(Stall::between(9000, 9210)));
    assert_eq!(
        (state.problems().len(), state.problems()[0].count()),
        (1, 2)
    );
}
