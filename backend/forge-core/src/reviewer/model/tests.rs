use alloc::string::{String, ToString};

use serde_json::json;

use super::{Config, Reply, ReplyError, Unset};

fn config() -> Config {
    Config::build()
        .url("http://127.0.0.1:11434".into())
        .model("qwen2.5-coder:1.5b".into())
        .context(12288)
        .curl("curl".into())
        .thinking(false)
        .done()
}

#[test]
fn a_request_keeps_the_builders_context_and_asks_for_first_tokens_only_when_told() {
    let body = config().chat_body("sys", "user", 3, true);
    assert_eq!(body["options"]["num_ctx"], 12288);
    assert_eq!(body["options"]["num_predict"], 3);
    assert_eq!(body["options"]["temperature"], 0);
    assert_eq!(body["stream"], false);
    // Three tokens of thinking would be no verdict at all.
    assert_eq!(body["think"], false);
    assert_eq!(body["logprobs"], true);
    assert_eq!(body["messages"][1]["content"], "user");
    assert_eq!(body["messages"][0]["content"], "sys");
    let plain = config().chat_body("sys", "user", 3, false);
    assert!(plain.get("logprobs").is_none());
    assert!(plain["options"].get("num_thread").is_none());
}

/// How likely the model thought its answer starts with `word`, summed
/// over the spellings it might use (" YES", "Yes", ...).
fn chance_of(reply: &Reply, word: &str) -> f64 {
    let want = word.to_ascii_lowercase();
    reply
        .first()
        .iter()
        .filter(|(t, _)| t.trim().to_ascii_lowercase() == want)
        .map(|(_, p)| p)
        .sum()
}

#[test]
fn a_reply_says_how_sure_the_model_was_of_its_first_word() {
    let doc = json!({
        "message": { "content": "YES" },
        "logprobs": [{ "token": "YES", "logprob": -0.1, "top_logprobs": [
            { "token": "YES", "logprob": libm::log(0.6) },
            { "token": " Yes", "logprob": libm::log(0.1) },
            { "token": "NO", "logprob": libm::log(0.3) },
        ]}],
        "prompt_eval_count": 40, "eval_count": 1,
    });
    let reply = Reply::read(&doc).unwrap();
    assert!((chance_of(&reply, "yes") - 0.7).abs() < 1e-9);
    assert!((chance_of(&reply, "NO") - 0.3).abs() < 1e-9);
    assert_eq!(reply.prompt_tokens(), 40);
    assert!(Reply::read(&json!({ "error": "model not found" })).is_err());
}

#[test]
fn a_refusal_says_what_ollama_or_curl_said() {
    let by_ollama = ReplyError::refused(&json!({ "error": "model not found" }), "curl: (22)\n");
    assert_eq!(by_ollama.to_string(), "ollama: model not found");
    let by_curl = ReplyError::refused(&json!(null), " curl: (7) no answer\n");
    assert_eq!(by_curl.to_string(), "ollama: curl: (7) no answer");
    let silent = Reply::read(&json!({})).unwrap_err();
    assert_eq!(silent.to_string(), "ollama answered without a message");
}

fn read(pairs: &[(&str, &str)]) -> Result<Config, Unset> {
    Config::read(|name| {
        pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_string())
    })
}

#[test]
fn the_model_is_on_loopback_or_there_is_none() {
    let url = ("LOSOS_REVIEWER_URL", " http://127.0.0.1:11434/ ");
    let model = ("LOSOS_REVIEWER_MODEL", " qwen2.5-coder:1.5b ");
    assert_eq!(read(&[url, model]), Ok(config()));
    assert_eq!(read(&[model]), Err(Unset::Missing));
    assert_eq!(read(&[url]), Err(Unset::Missing));
    assert_eq!(
        read(&[url, ("LOSOS_REVIEWER_MODEL", " ")]),
        Err(Unset::Missing)
    );
    assert_eq!(
        read(&[("LOSOS_REVIEWER_URL", "https://ai.example/"), model]),
        Err(Unset::NotLoopback(String::from("https://ai.example")))
    );
    let all = [
        url,
        model,
        ("LOSOS_REVIEWER_CONTEXT", " 4096 "),
        ("LOSOS_REVIEWER_CURL", "/bin/curl"),
        ("LOSOS_AI_THINKING", " 1 "),
    ];
    let full = read(&all).unwrap();
    assert_eq!((full.context(), full.thinking()), (4096, true));
    assert_eq!(*full.curl(), "/bin/curl");
}

#[test]
fn a_model_without_a_tag_is_the_latest() {
    let named = |model: &str| config().with_model(model.into());
    let tags = json!({ "models": [{ "name": "one:latest" }, { "name": "two:7b" }] });
    assert!(named("one").is_in(&tags));
    assert!(named("two:7b").is_in(&tags));
    assert!(!named("two").is_in(&tags));
    assert!(!named("one").is_in(&json!({})));
}
