use super::*;

fn config() -> Config {
    Config {
        url: "http://127.0.0.1:11434".into(),
        model: "qwen2.5-coder:1.5b".into(),
        context: 12288,
        curl: "curl".into(),
        thinking: false,
    }
}

#[test]
fn a_request_keeps_the_builders_context_and_asks_for_first_tokens_only_when_told() {
    let body = chat_body(&config(), "sys", "user", 3, true);
    assert_eq!(body["options"]["num_ctx"], 12288);
    assert_eq!(body["options"]["num_predict"], 3);
    assert_eq!(body["options"]["temperature"], 0);
    assert_eq!(body["stream"], false);
    // Three tokens of thinking would be no verdict at all.
    assert_eq!(body["think"], false);
    assert_eq!(body["logprobs"], true);
    assert_eq!(body["messages"][1]["content"], "user");
    let plain = chat_body(&config(), "sys", "user", 3, false);
    assert!(plain.get("logprobs").is_none());
    assert!(plain["options"].get("num_thread").is_none());
}

#[test]
fn a_reply_says_how_sure_the_model_was_of_its_first_word() {
    let doc = json!({
        "message": { "content": "YES" },
        "logprobs": [{ "token": "YES", "logprob": -0.1, "top_logprobs": [
            { "token": "YES", "logprob": (0.6f64).ln() },
            { "token": " Yes", "logprob": (0.1f64).ln() },
            { "token": "NO", "logprob": (0.3f64).ln() },
        ]}],
        "prompt_eval_count": 40, "eval_count": 1,
    });
    let r = read_reply(&doc).unwrap();
    assert!((r.chance_of("yes") - 0.7).abs() < 1e-9);
    assert!((r.chance_of("NO") - 0.3).abs() < 1e-9);
    assert_eq!(r.prompt_tokens, 40);
    assert!(read_reply(&json!({ "error": "model not found" })).is_err());
}
