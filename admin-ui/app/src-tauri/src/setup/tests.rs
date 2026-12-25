use super::*;

#[test]
fn a_call_is_read_with_its_arguments_and_others_are_left() {
    let read = |name: &str, args: Value| Ask::read(name, &InvokeBody::Json(args));
    assert!(matches!(read("desk", json!({})), Some(Ask::Desk)));
    assert!(matches!(
        read("sign_in", json!({ "url": "https://a", "accepted": null })),
        Some(Ask::SignIn { url, accepted: None }) if url == "https://a"
    ));
    assert!(matches!(
        read("set_up", json!({ "parts": ["repos", "agents"], "tools": ["codex"] })),
        Some(Ask::SetUp { parts, tools })
            if parts == [Part::Repos, Part::Agents] && tools == ["codex"]
    ));
    assert!(read("set_up", json!({ "parts": ["sudo"], "tools": [] })).is_none());
    assert!(read("open_box", json!({ "url": "https://a" })).is_none());
}
