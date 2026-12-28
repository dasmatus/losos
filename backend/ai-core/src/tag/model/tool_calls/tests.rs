use super::*;
use serde_json::json;

#[test]
fn pieces_of_two_calls_become_two_calls() {
    let mut reply = Reply::default();
    let pieces = [
        json!({ "index": 0, "id": "a", "function": { "name": "tag_config", "arguments": "{" } }),
        json!({ "index": 1, "id": "b", "function": { "name": "skill_list" } }),
        json!({ "index": 0, "function": { "arguments": "}" } }),
    ];
    reply.merge_tool_calls(&pieces).unwrap();
    assert_eq!(reply.tool_calls().len(), 2);
    assert_eq!(*reply.tool_calls()[0].arguments(), "{}");
    assert_eq!(*reply.tool_calls()[1].name(), "skill_list");
}

#[test]
fn an_index_past_the_bound_makes_no_room() {
    for index in [16, 4_000_000_000, u64::MAX] {
        let mut reply = Reply::default();
        let calls = [json!({ "index": index, "id": "a" })];
        assert!(reply.merge_tool_calls(&calls).is_err(), "{index}");
        assert_eq!(reply.tool_calls().len(), 0);
    }
}
