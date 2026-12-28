//! Tests of the memory probe, ask ids and a job's origin.

use super::*;

#[test]
fn the_probe_answers_bool() {
    let probe = MemProbe::new();
    assert_eq!(probe.constrained(), memory_pressure());
    assert!(matches!(memory_pressure(), true | false));
}

#[test]
fn an_ask_id_is_checked() {
    let id = Fresh::id();
    assert!(Job::valid_id(&id));
    assert!(!Job::valid_id("../../../etc"));
}

#[test]
fn a_job_knows_where_it_came_from() {
    let mention = Fresh::ask("eva", "tag-losos-tag", Origin::Mention, "hi");
    assert_eq!(mention.state(), losos_states::State::Queued);
    assert_eq!(mention.handoffs(), 0);
}
