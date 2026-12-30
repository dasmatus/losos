use crate::http::admin_token::AdminToken;
use crate::http::market::llm_chat::ModelChat;
use losos_wire_core::field::Field;

#[test]
fn a_chat_body_is_read_field_by_field_and_a_wrong_kind_is_missing() {
    let doc = serde_json::json!({
        "meter": "mtr_ab",
        "messages": [{ "role": "user", "content": "hi" }],
        "maxTokens": 32,
        "temperature": 0.2,
        "stop": "END",
    });
    let ask = ModelChat::chat_ask(&doc).expect("a chat");
    assert_eq!(*ask.meter(), "mtr_ab");
    assert_eq!(
        *ask.messages(),
        vec![("user".to_string(), "hi".to_string())]
    );
    assert_eq!(ask.max_tokens(), Some(32));
    assert_eq!(ask.temperature(), Some(0.2));
    assert_eq!(ask.top_p(), None);
    assert_eq!(*ask.stop(), vec!["END".to_string()]);
    for bad in [
        serde_json::json!({ "messages": [] }),
        serde_json::json!({ "meter": "mtr_ab", "messages": "hi" }),
        serde_json::json!({ "meter": "mtr_ab", "messages": [{ "role": "user" }] }),
        serde_json::json!({ "meter": "mtr_ab", "messages": [], "maxTokens": -1 }),
        serde_json::json!({ "meter": "mtr_ab", "messages": [], "temperature": "hot" }),
        serde_json::json!({ "meter": "mtr_ab", "messages": [], "stop": [1] }),
    ] {
        assert!(ModelChat::chat_ask(&bad).is_none(), "{bad}");
    }
    assert_eq!(
        Field::units(
            &serde_json::json!({ "spendPerHour": "250000" }),
            "spendPerHour"
        ),
        Some(250_000)
    );
    assert_eq!(
        Field::units(
            &serde_json::json!({ "spendPerHour": 250_000 }),
            "spendPerHour"
        ),
        Some(250_000)
    );
    assert_eq!(
        Field::units(
            &serde_json::json!({ "spendPerHour": "2.5" }),
            "spendPerHour"
        ),
        None
    );
}

#[test]
fn token_is_64_hex_chars_mode_600_and_stable_across_calls() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("losos-token-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("token");
    let _ = std::fs::remove_file(&path);

    let first = AdminToken::ensure_token(&path).unwrap();
    assert_eq!(first.len(), 64, "the VM test asserts exactly 64 chars");
    assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(first.chars().all(|c| !c.is_ascii_uppercase()));

    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);

    // No trailing newline: the file content is exactly the token.
    assert_eq!(std::fs::read_to_string(&path).unwrap(), first);

    // An existing token is reused, never regenerated.
    assert_eq!(AdminToken::ensure_token(&path).unwrap(), first);

    std::fs::remove_dir_all(&dir).ok();
}
