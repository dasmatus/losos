//! The box's Ollama as an OpenAI-compatible endpoint. Loopback only and
//! keyless, so an ask and its material stay on the box.

use alloc::format;
use alloc::string::{String, ToString};
use core::net::Ipv4Addr;

use serde_json::Value;

use super::ModelName;

/// Where the model answers, and which one is asked.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Endpoint {
    base_url: String,
    model: String,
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
mod tests;
