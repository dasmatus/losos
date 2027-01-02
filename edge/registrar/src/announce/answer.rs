//! What the edge last said to this box, in a file lososd reads
//! (`--answer-file`, `backend/edge-core/src/joining.rs`): a box counts as
//! joined to a gateway only once the gateway took it, and the Mesh page says
//! why one did not.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use reqwest::StatusCode;
use serde::{Deserialize, Serialize};

/// One answer, as the file holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Said {
    url: String,
    taken: bool,
    manages: bool,
    /// The HTTP status of a refusal; none when the edge did not answer.
    status: Option<u16>,
}

/// The part of a heartbeat's answer that says whether the edge manages boxes.
/// An edge from before it said so does, when it is a gateway at all.
#[derive(Deserialize)]
struct Manages {
    #[serde(default)]
    manages: Option<bool>,
}

impl Said {
    /// The edge at `url` took a heartbeat and answered with `body`.
    pub(super) fn taken(url: &str, body: Option<&str>) -> Self {
        let manages = body
            .and_then(|text| serde_json::from_str::<Manages>(text).ok())
            .and_then(|answer| answer.manages);
        Self {
            url: url.to_string(),
            taken: true,
            manages: manages.unwrap_or(true),
            status: None,
        }
    }

    /// The edge at `url` refused this box, or did not answer.
    pub(super) fn refused(url: &str, status: Option<StatusCode>) -> Self {
        Self {
            url: url.to_string(),
            taken: false,
            manages: false,
            status: status.map(|code| code.as_u16()),
        }
    }
}

/// The file, written only when the answer changes.
#[derive(Default)]
pub(super) struct AnswerFile {
    last: Mutex<Option<Said>>,
}

impl AnswerFile {
    /// Keep `said` in `file`. Best effort: the next call says it again.
    pub(super) fn keep(&self, file: Option<&str>, said: Said) {
        let Some(file) = file.map(Path::new) else {
            return;
        };
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if last.as_ref() == Some(&said) && file.exists() {
            return;
        }
        match Self::write(file, &said) {
            Ok(()) => *last = Some(said),
            Err(error) => {
                tracing::warn!(file = %file.display(), "could not keep the edge's answer: {error}");
            }
        }
    }

    /// Whole or not at all: lososd reads it while this runs.
    fn write(file: &Path, said: &Said) -> std::io::Result<()> {
        let next = file.with_extension("new");
        std::fs::write(&next, serde_json::to_vec(said)?)?;
        std::fs::rename(next, file)
    }
}

#[cfg(test)]
mod tests;
