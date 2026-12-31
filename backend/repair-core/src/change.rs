//! One change OpenCode asks for, as its answer writes it.

use alloc::string::String;

use serde::Deserialize;
use serde_json::Value;

/// `{"service", "set", "name", "to"}`. A key it does not have is refused, so
/// nothing in an answer is passed over in silence.
#[derive(Debug, Clone, PartialEq, Deserialize, losos_fields::Fields)]
#[fields(get(service, name, to), copy(set))]
#[serde(deny_unknown_fields)]
pub struct Change {
    /// The service's alias.
    #[serde(default)]
    service: String,
    set: Target,
    /// The setting's name, or the volume's alias.
    #[serde(default)]
    name: String,
    /// The new value; `null` takes a setting away.
    #[serde(default)]
    to: Value,
}

/// What may change at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Environment,
    Command,
    Healthcheck,
    ImageTag,
    VolumePath,
    Port,
}

impl Target {
    /// The word the pages translate.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Environment => "environment",
            Self::Command => "command",
            Self::Healthcheck => "healthcheck",
            Self::ImageTag => "imageTag",
            Self::VolumePath => "volumePath",
            Self::Port => "port",
        }
    }
}
