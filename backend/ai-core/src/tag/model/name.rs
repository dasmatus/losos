//! The names of models: Ollama's tags, and the names assistants were saved
//! with before the box had Ollama.

use alloc::format;
use alloc::string::String;

/// The names of the box's models.
pub struct ModelName;

impl ModelName {
    /// The built-in assistant's model, and everyone's when the box names
    /// none. The same as `losos.ai.model` in modules/options.nix: a small
    /// model with vision, tools and thinking.
    #[must_use]
    pub fn fallback() -> &'static str {
        "qwen3.5:0.8b"
    }

    /// The Ollama tag for a saved model name: an old Unsloth repository
    /// becomes the model it stood for, anything else is kept as written.
    #[must_use]
    pub fn saved(name: &str) -> &str {
        match name.trim() {
            "unsloth/gemma-3-270m-it-GGUF" => "gemma3:270m",
            "unsloth/Qwen3.5-0.8B-GGUF" => "qwen3.5:0.8b",
            "unsloth/Qwen3.5-2B-GGUF" => "qwen3.5:2b",
            "unsloth/gemma-3-1b-it-GGUF" => "gemma3:1b",
            "unsloth/DeepSeek-R1-Distill-Qwen-1.5B-GGUF" => "deepseek-r1:1.5b",
            "unsloth/Qwen3.5-4B-GGUF" => "qwen3.5:4b",
            other => other,
        }
    }

    /// The name with its version written out.
    #[must_use]
    pub fn full(name: &str) -> String {
        if name.contains(':') {
            name.into()
        } else {
            format!("{name}:latest")
        }
    }

    /// Whether two Ollama names are one model: `name` and `name:latest` are.
    #[must_use]
    pub fn same(one: &str, other: &str) -> bool {
        Self::full(one) == Self::full(other)
    }
}

#[cfg(test)]
mod tests {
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
}
