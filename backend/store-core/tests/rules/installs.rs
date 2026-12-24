//! The store's own document and its install records.

use losos_store_core::State;

#[test]
fn a_state_document_has_exactly_the_aggregate_shape() {
    let state = State::default();
    let doc = serde_json::to_value(&state).unwrap();
    assert_eq!(doc, serde_json::json!({"installed": [], "shares": []}));
}

#[test]
fn a_fresh_token_gives_an_id_no_record_has() {
    let state = State::default();
    let token = "0123456789abcdef-the-rest";
    assert_eq!(
        state.free_id(token).as_deref(),
        Some("ins-0123456789abcdef")
    );
}
