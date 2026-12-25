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

#[test]
fn the_list_leaves_out_what_an_item_was_set_up_with() {
    let kept = serde_json::json!({
        "installed": [{
            "id": "ins-1", "itemId": "service:redis", "kind": "service", "name": "Redis",
            "source": "Docker Hub", "publisher": "redis", "installRef": "redis:8",
            "target": "box", "values": { "REDIS_USER": "eva" },
            "installedAt": "2026-01-01T00:00:00Z",
        }],
        "shares": [],
    });
    let state: State = serde_json::from_value(kept).unwrap();
    assert!(state.installed()[0].values().is_some());
    let listed = state.shown_to("eva");
    assert_eq!(*listed.items()[0].name(), "Redis");
    assert_eq!(*listed.items()[0].values(), None);
}
