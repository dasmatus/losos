//! Which pictures arrive blurred.

use serde::{Deserialize, Serialize};

/// Which pictures arrive blurred.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Blur {
    /// Every picture, but those from people the person trusts.
    #[default]
    Everyone,
    /// Pictures from people who are neither on this box, in the person's
    /// contacts nor trusted.
    Strangers,
    /// None. Only for a person marked as an adult.
    Nobody,
}

impl Blur {
    #[must_use]
    pub fn parse(said: &str) -> Option<Blur> {
        match said {
            "everyone" => Some(Blur::Everyone),
            "strangers" => Some(Blur::Strangers),
            "nobody" => Some(Blur::Nobody),
            _ => None,
        }
    }
}
