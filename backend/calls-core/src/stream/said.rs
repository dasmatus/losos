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
mod tests {
    use super::*;

    #[test]
    fn the_page_reads_these_shapes() {
        let said = |said: Said| serde_json::to_string(&said).unwrap();
        assert_eq!(said(Said::Live), r#"{"type":"live"}"#);
        let stopped = Said::Ended { error: None };
        assert_eq!(said(stopped), r#"{"type":"ended","error":null}"#);
        let failed = Said::Ended {
            error: Some("streamFailed"),
        };
        assert_eq!(said(failed), r#"{"type":"ended","error":"streamFailed"}"#);
    }
}
