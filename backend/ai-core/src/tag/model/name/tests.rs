use super::*;

#[test]
fn the_fallback_model_matches_the_box_default() {
    // Must stay in lock-step with `losos.ai.model` in modules/options.nix.
    assert_eq!(ModelName::fallback(), "qwen3.5:0.8b");
}

#[test]
fn old_unsloth_names_read_as_ollama_tags() {
    assert_eq!(ModelName::saved("unsloth/Qwen3.5-2B-GGUF"), "qwen3.5:2b");
    assert_eq!(ModelName::saved(" gemma3:1b "), "gemma3:1b");
    assert!(ModelName::same("qwen3.5:0.8b", "qwen3.5:0.8b"));
    assert!(ModelName::same("tiny", "tiny:latest"));
    assert!(!ModelName::same("gemma3:1b", "gemma3:4b"));
}
