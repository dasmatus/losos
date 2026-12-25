//! The box's Ollama as an OpenAI-compatible endpoint. Loopback only and
//! keyless, so an ask and its material stay on the box.

use alloc::format;
use alloc::string::{String, ToString};
use core::net::Ipv4Addr;

use serde_json::Value;

use super::ModelName;

/// Where the model answers, and which one is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub base_url: String,
    pub model: String,
}

impl Endpoint {
    /// Refuses any address that is not loopback: nothing confidential is
    /// ever sent to a hosted endpoint. A blank model is the fallback one.
    /// # Errors
    /// When the address is missing or not loopback.
    pub fn new(base_url: &str, model: &str) -> Result<Self, String> {
        let base_url = base_url.trim().trim_end_matches('/').to_string();
        if base_url.is_empty() {
            return Err("no model endpoint configured".into());
        }
        if !Self::is_loopback(&base_url) {
            return Err(format!(
                "the model endpoint must be on loopback; refusing {base_url}"
            ));
        }
        let model = if model.trim().is_empty() {
            ModelName::fallback()
        } else {
            ModelName::saved(model)
        };
        Ok(Self {
            base_url,
            model: model.to_string(),
        })
    }

    /// The endpoint from a lookup of the environment's values, for `model`
    /// or else the box's. `LOSOS_TAG_URL` is the address; two older names of
    /// it are read too.
    /// # Errors
    /// When the address is not loopback.
    pub fn of(
        lookup: impl Fn(&str) -> Option<String>,
        model: Option<&str>,
    ) -> Result<Self, String> {
        let filled = |value: &String| !value.trim().is_empty();
        let url = lookup("LOSOS_TAG_URL")
            .or_else(|| lookup("LOSOS_TAG_UNSLOTH_URL"))
            .or_else(|| lookup("LOSOS_UNSLOTH_URL"))
            .filter(filled);
        let model = model
            .map(str::to_string)
            .filter(filled)
            .or_else(|| lookup("LOSOS_TAG_MODEL"))
            .unwrap_or_default();
        Self::new(url.as_deref().unwrap_or("http://127.0.0.1:11434"), &model)
    }

    /// Whether `url` is on this machine.
    fn is_loopback(url: &str) -> bool {
        let authority = url
            .trim()
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .split('/')
            .next()
            .unwrap_or("")
            .split('@')
            .next_back()
            .unwrap_or("");
        // The host without its port, honouring [v6] literals.
        let host = if let Some(rest) = authority.strip_prefix('[') {
            rest.split(']').next()
        } else {
            authority.split(':').next()
        }
        .unwrap_or("");
        matches!(host, "localhost" | "::1" | "0.0.0.0")
            || host.parse::<Ipv4Addr>().is_ok_and(|ip| ip.is_loopback())
    }

    /// Whether the list Ollama answers on `/api/tags` holds the model;
    /// `None` when it is no such list.
    #[must_use]
    pub fn is_held(&self, tags: &Value) -> Option<bool> {
        let models = tags.get("models")?.as_array()?;
        Some(models.iter().any(|held| {
            ["name", "model"]
                .iter()
                .filter_map(|key| held.get(*key).and_then(Value::as_str))
                .any(|name| ModelName::same(name, &self.model))
        }))
    }

    /// What names one download, so that it runs once however many asks want
    /// it.
    #[must_use]
    pub fn pull_key(&self) -> String {
        format!("{} {}", self.base_url, ModelName::full(&self.model))
    }
}

#[cfg(test)]
mod tests {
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
}
