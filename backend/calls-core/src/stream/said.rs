//! What the streaming page is told.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Said {
    /// ffmpeg runs, so the page may send its recording.
    Live,
    /// The stream is over, with a code when the page did not end it.
    Ended { error: Option<&'static str> },
}

#[cfg(test)]
mod tests;
