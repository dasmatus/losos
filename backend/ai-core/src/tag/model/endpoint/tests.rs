use super::*;
use serde_json::json;

#[test]
fn loopback_only() {
    for here in [
        "http://127.0.0.1:11434",
        "http://localhost:9000",
        "http://127.0.0.1",
        "http://[::1]:11434",
    ] {
        assert!(Endpoint::is_loopback(here), "{here}");
    }
    for elsewhere in [
        "http://api.unsloth.ai",
        "https://example.com",
        "http://192.168.1.5:8888",
        "http://127.0.0.1@example.com",
    ] {
        assert!(!Endpoint::is_loopback(elsewhere), "{elsewhere}");
    }
}

#[test]
fn refuses_hosted_endpoint() {
    assert!(Endpoint::new("http://api.unsloth.ai", "x").is_err());
    assert!(Endpoint::new("https://example.com/v1", "x").is_err());
    assert!(Endpoint::new("http://127.0.0.1:11434", "x").is_ok());
}

#[test]
fn no_key_and_keyless_default() {
    let at = Endpoint::new("http://127.0.0.1:11434/", "").unwrap();
    assert_eq!(at.model, ModelName::fallback());
    assert_eq!(at.base_url, "http://127.0.0.1:11434");
    let old = Endpoint::new(&at.base_url, "unsloth/gemma-3-1b-it-GGUF").unwrap();
    assert_eq!(old.model, "gemma3:1b");
}

#[test]
fn an_assistants_model_comes_before_the_boxs() {
    let lookup = |name: &str| match name {
        "LOSOS_UNSLOTH_URL" => Some("http://localhost:9000".into()),
        "LOSOS_TAG_MODEL" => Some("tiny".into()),
        _ => None,
    };
    let own = Endpoint::of(lookup, Some("gemma3:1b")).unwrap();
    assert_eq!(own.model, "gemma3:1b");
    assert_eq!(own.base_url, "http://localhost:9000");
    assert_eq!(Endpoint::of(lookup, Some(" ")).unwrap().model, "tiny");
    let bare = Endpoint::of(|_| None, None).unwrap();
    assert_eq!(bare.pull_key(), "http://127.0.0.1:11434 qwen3.5:0.8b");
}

#[test]
fn a_held_model_is_found_under_either_name() {
    let at = Endpoint::new("http://localhost", "tiny").unwrap();
    let held = json!({ "models": [{ "name": "x" }, { "model": "tiny:latest" }] });
    assert_eq!(at.is_held(&held), Some(true));
    assert_eq!(at.is_held(&json!({ "models": [] })), Some(false));
    assert_eq!(at.is_held(&json!({})), None);
}
