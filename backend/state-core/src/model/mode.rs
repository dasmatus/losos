//! Whether the box shares its storage.

use alloc::string::String;
use serde::{Deserialize, Deserializer, Serialize};

/// Sharing posture. `local` keeps storage private; `mesh` joins the Docker
/// Swarm cluster, and is the one source of truth for `sharingMyStorage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Storage stays private.
    Local,
    /// Storage is shared with the mesh.
    Mesh,
}

impl Mode {
    /// The wire spelling (`"local"` / `"mesh"`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Local => "local",
            Mode::Mesh => "mesh",
        }
    }

    /// Exact-match parse; anything else is `None`. Callers at every transport
    /// boundary reject `None` with the message
    /// `mode must be 'local' or 'mesh'`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Mode> {
        match text {
            "local" => Some(Mode::Local),
            "mesh" => Some(Mode::Mesh),
            _ => None,
        }
    }

    /// Accept any string for `mode`, falling back to `local` when it is not
    /// one of the two known spellings.
    pub(super) fn lenient<'de, D>(input: D) -> Result<Mode, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(input)?;
        Ok(Mode::parse(&raw).unwrap_or(Mode::Local))
    }
}
