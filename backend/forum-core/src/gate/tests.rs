use super::*;

#[test]
fn only_a_closed_gate_has_something_to_say() {
    assert_eq!(Gate::opened().closed_message(), None);
    assert_eq!(
        Gate::closed("noEdge").closed_message().as_deref(),
        Some("forum.gate.noEdge")
    );
}
