use crate::http::admin_token::AdminToken;
use crate::http::asked::Asked;
use crate::http::claim::origin::ClaimOrigin;
use crate::http::market::llm_chat::ModelChat;

fn json_type() -> &'static str {
    "application/json"
}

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
        Asked::field_units(
            &serde_json::json!({ "spendPerHour": "250000" }),
            "spendPerHour"
        ),
        Some(250_000)
    );
    assert_eq!(
        Asked::field_units(
            &serde_json::json!({ "spendPerHour": 250_000 }),
            "spendPerHour"
        ),
        Some(250_000)
    );
    assert_eq!(
        Asked::field_units(
            &serde_json::json!({ "spendPerHour": "2.5" }),
            "spendPerHour"
        ),
        None
    );
}

#[test]
fn claim_from_the_box_own_page_passes() {
    assert_eq!(
        ClaimOrigin::claim_fault(
            Some(json_type()),
            Some("mattbox.local"),
            Some("http://mattbox.local"),
            "mattbox"
        ),
        None
    );
    assert_eq!(
        ClaimOrigin::claim_fault(
            Some("application/json; charset=utf-8"),
            Some("MattBox.local:443"),
            Some("https://mattbox.local"),
            "mattbox"
        ),
        None
    );
    assert_eq!(
        ClaimOrigin::claim_fault(
            Some(json_type()),
            Some("192.168.1.20"),
            Some("http://192.168.1.20"),
            "mattbox"
        ),
        None
    );
    assert_eq!(
        ClaimOrigin::claim_fault(Some(json_type()), Some("[fe80::1]:80"), None, "mattbox"),
        None
    );
    // curl on the box, or a VM test talking to lososd directly.
    assert_eq!(
        ClaimOrigin::claim_fault(Some(json_type()), Some("127.0.0.1:8082"), None, "mattbox"),
        None
    );
    // A browser reaching this box through a port forward (a VM's
    // `localhost:8080`): the page's own host is `localhost`.
    assert_eq!(
        ClaimOrigin::claim_fault(
            Some(json_type()),
            Some("localhost:8080"),
            Some("http://localhost:8080"),
            "mattbox"
        ),
        None
    );
}

#[test]
fn claim_as_a_simple_request_is_refused() {
    // What a cross-site page sends to skip the CORS preflight.
    assert!(
        ClaimOrigin::claim_fault(Some("text/plain"), Some("mattbox.local"), None, "mattbox")
            .is_some()
    );
    assert!(ClaimOrigin::claim_fault(None, Some("mattbox.local"), None, "mattbox").is_some());
    assert!(ClaimOrigin::claim_fault(
        Some("application/x-www-form-urlencoded"),
        Some("mattbox.local"),
        None,
        "mattbox"
    )
    .is_some());
}

#[test]
fn claim_under_dns_rebinding_is_refused() {
    // Same-origin to the browser, but the Host is the attacker's name.
    assert!(ClaimOrigin::claim_fault(
        Some(json_type()),
        Some("evil.example:80"),
        Some("http://evil.example"),
        "mattbox"
    )
    .is_some());
    assert!(
        ClaimOrigin::claim_fault(Some(json_type()), Some("evil.example"), None, "mattbox")
            .is_some()
    );
    assert!(ClaimOrigin::claim_fault(
        Some(json_type()),
        Some("mattbox.evil.example"),
        None,
        "mattbox"
    )
    .is_some());
    assert!(ClaimOrigin::claim_fault(Some(json_type()), None, None, "mattbox").is_some());
    // An unreadable hostname leaves only IP literals.
    assert!(ClaimOrigin::claim_fault(Some(json_type()), Some(".local"), None, "").is_some());
}

#[test]
fn claim_from_another_origin_is_refused() {
    assert!(ClaimOrigin::claim_fault(
        Some(json_type()),
        Some("mattbox.local"),
        Some("https://evil.example"),
        "mattbox"
    )
    .is_some());
    assert!(ClaimOrigin::claim_fault(
        Some(json_type()),
        Some("mattbox.local"),
        Some("null"),
        "mattbox"
    )
    .is_some());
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
