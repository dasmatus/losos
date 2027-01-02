use super::*;

#[test]
fn the_request_carries_only_what_the_model_has() {
    let body = |able: bool, manner: Manner| {
        ChatRequest {
            model: "m",
            messages: &[json!({ "role": "user", "content": "hi" })],
            tools: &[json!({ "type": "function" })],
            can: Capabilities::new(able, able),
            manner,
        }
        .body()
    };
    let full = body(true, Manner::of(false, true));
    assert_eq!(full["tool_choice"], "auto");
    assert_eq!(full["reasoning_effort"], "low");
    assert_eq!(full["temperature"], 0.2);
    let greeting = body(true, Manner::of(true, false));
    assert_eq!(greeting["reasoning_effort"], "none");
    assert_eq!(greeting["temperature"], 0.2);
    let bare = body(false, Manner::of(false, false));
    assert!(bare.get("temperature").is_none());
    assert!(bare.get("tools").is_none() && bare.get("reasoning_effort").is_none());
    assert!(bare.get("enable_tools").is_none() && bare.get("enable_thinking").is_none());
}
