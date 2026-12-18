//! The body of `POST /api/devices/backups`: the computer's name, and which
//! one credential to make when not both; another `only` is refused.

use serde::Deserialize;

/// Which credential `only` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Only {
    Cloud,
    Repos,
}

/// What the computer asked for.
#[derive(Debug, Deserialize)]
pub struct Ask {
    pub device: String,
    #[serde(default)]
    pub only: Option<Only>,
}

impl Ask {
    /// The body, when it has this shape.
    #[must_use]
    pub fn read(body: &[u8]) -> Option<Ask> {
        serde_json::from_slice(body).ok()
    }

    /// `only` as [`super::Backups::mint`] takes it.
    #[must_use]
    pub fn only(&self) -> Option<&'static str> {
        self.only.map(|only| match only {
            Only::Cloud => "cloud",
            Only::Repos => "repos",
        })
    }
}
