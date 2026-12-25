//! Which model writes, where it is, and whether it is ready.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::time::Duration;

use serde_json::{json, Value};

/// The box's settings as `modules/builder.nix` puts them in the environment,
/// unread: `LOSOS_BUILDER_URL` (Ollama's address), `LOSOS_BUILDER_MODEL`,
/// `LOSOS_BUILDER_CONTEXT` and `LOSOS_BUILDER_TRY_SECS`.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(set, with(url, model), build)]
pub struct Settings {
    url: String,
    model: Option<String>,
    context: Option<String>,
    try_secs: Option<String>,
}

/// Where the model is, and what a build asks of it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Config {
    url: String,
    model: String,
    /// The context window, in tokens.
    context: u32,
    /// How long a build waits for the page to try an app.
    try_wait: Duration,
}

/// Whether the model is there to ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ready {
    Yes,
    /// Ollama does not answer yet.
    Starting,
    /// It has not got the model yet.
    Downloading,
}

impl Config {
    /// The model when the configuration names none: the builder's default
    /// (`losos.ai.model` in `modules/options.nix`), in lock-step with it.
    #[must_use]
    pub fn default_model() -> &'static str {
        "qwen3.5:0.8b"
    }

    /// The context window when the configuration names none. Either prompt
    /// is about 2,300 tokens, an answer at most `Limit::AnswerTokens`, and
    /// the rest is the request and the widget or app to change.
    #[must_use]
    pub fn default_context() -> u32 {
        12_288
    }

    /// Read the settings. The model is on loopback only: the description is
    /// the owner's, and so is the widget being changed.
    ///
    /// # Errors
    /// The address, when it is not on loopback.
    pub fn read(settings: &Settings) -> Result<Config, String> {
        let url = settings.url.trim().trim_end_matches('/').to_string();
        if !(url.starts_with("http://127.") || url.starts_with("http://localhost")) {
            return Err(url);
        }
        let model = settings
            .model
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(Self::default_model());
        let context = settings
            .context
            .as_deref()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(Self::default_context());
        let try_secs = settings
            .try_secs
            .as_deref()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(30);
        Ok(Config {
            url,
            model: model.to_string(),
            context,
            try_wait: Duration::from_secs(try_secs),
        })
    }

    /// The model names in Ollama's `GET /api/tags`.
    #[must_use]
    pub fn listed(tags: &Value) -> Vec<String> {
        tags["models"].as_array().map_or_default(|all| {
            all.iter()
                .filter_map(|model| model["name"].as_str().map(str::to_string))
                .collect()
        })
    }

    /// Whether Ollama has the model, by the names it lists.
    #[must_use]
    pub fn ready(&self, listed: &[String]) -> Ready {
        if listed
            .iter()
            .any(|name| Self::same_model(name, &self.model))
        {
            Ready::Yes
        } else {
            Ready::Downloading
        }
    }

    /// A model name as Ollama lists it, `llama3.2:3b`, matches the one asked
    /// for; a name without a tag means `:latest`.
    pub(crate) fn same_model(listed: &str, wanted: &str) -> bool {
        let full = |name: &str| {
            if name.contains(':') {
                name.to_string()
            } else {
                format!("{name}:latest")
            }
        };
        full(listed) == full(wanted)
    }

    /// `GET /api/builder` on a box that runs no builder.
    #[must_use]
    pub fn off() -> Value {
        json!({ "available": false, "reason": "off" })
    }

    /// `GET /api/builder`: whether the model is there to ask, and the recent
    /// builds. A build that is running shows even while the list of models
    /// cannot be read: Ollama answers one request at a time on a small box.
    #[must_use]
    pub fn view(&self, ready: Ready, builds: &[Value]) -> Value {
        let reason = match ready {
            Ready::Yes => None,
            Ready::Starting => Some("starting"),
            Ready::Downloading => Some("downloading"),
        };
        match reason {
            Some(reason) if builds.iter().all(|build| build["status"] != "running") => {
                json!({ "available": false, "reason": reason, "model": self.model })
            }
            _ => json!({ "available": true, "model": self.model, "builds": builds }),
        }
    }
}
