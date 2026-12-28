//! The box's settings, and whether its model is ready.

use core::time::Duration;

use alloc::string::{String, ToString};

use serde_json::json;

use super::Given;
use crate::builder::{Config, Ready, Settings};

#[test]
fn the_fallback_model_matches_the_box_default() {
    // Must stay in lock-step with `losos.ai.model` in modules/options.nix.
    assert_eq!(Config::default_model(), "qwen3.5:0.8b");
}

#[test]
fn a_model_without_a_tag_is_its_latest() {
    assert!(Config::same_model(
        "qwen2.5-coder:1.5b",
        "qwen2.5-coder:1.5b"
    ));
    assert!(Config::same_model("qwen:latest", "qwen"));
    assert!(!Config::same_model("llama3.2:1b", "llama3.2:3b"));
}

#[test]
fn the_settings_fall_back_and_the_model_is_on_loopback_only() {
    let mut settings = Settings::default()
        .with_url(" http://127.0.0.1:11434/ ".into())
        .with_model(Some("  ".into()));
    let config = Config::read(&settings).unwrap();
    assert_eq!(*config.url(), "http://127.0.0.1:11434");
    assert_eq!(*config.model(), Config::default_model());
    assert_eq!(config.context(), 12288);
    assert_eq!(*config.try_wait(), Duration::from_secs(30));

    settings.set_model(Some(" small:1b ".into()));
    settings.set_context(Some(" 4096 ".into()));
    settings.set_try_secs(Some("1".into()));
    let config = Config::read(&settings).unwrap();
    assert_eq!(
        (config.model().as_str(), config.context()),
        ("small:1b", 4096)
    );
    assert_eq!(*config.try_wait(), Duration::from_secs(1));

    settings.set_url("http://192.168.1.4:11434/".into());
    assert_eq!(
        Config::read(&settings).unwrap_err(),
        "http://192.168.1.4:11434"
    );
}

#[test]
fn a_model_not_ready_is_named_unless_a_build_is_running() {
    let config = Given::config();
    let tags = json!({ "models": [{ "name": Config::default_model() }, { "size": 1 }] });
    let names = Config::listed(&tags);
    assert_eq!(names, [Config::default_model().to_string()]);
    assert_eq!(config.ready(&names), Ready::Yes);
    assert_eq!(config.ready(&[] as &[String]), Ready::Downloading);

    let model = Config::default_model();
    assert_eq!(
        config.view(Ready::Starting, &[json!({ "status": "done" })]),
        json!({ "available": false, "reason": "starting", "model": model })
    );
    let running = [json!({ "status": "running" })];
    assert_eq!(
        config.view(Ready::Downloading, &running),
        json!({ "available": true, "model": model, "builds": running })
    );
}
