//! Which native document a packed file holds.

use serde::{Deserialize, Serialize};

/// Which native LosOS document a packed file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// `.paper` document, packed as `.paperx`.
    #[serde(rename = "paper")]
    Paper,
    /// `.slides` presentation, packed as `.slidesx`.
    #[serde(rename = "slides")]
    Slides,
    /// `.tmplt` template, packed as `.tmpltx`.
    #[serde(rename = "tmplt")]
    Template,
    /// `.canvas` diagram (JSON Canvas), packed as `.canvasx`.
    #[serde(rename = "canvas")]
    Canvas,
}

impl Kind {
    /// Packed extension `paperx`/`slidesx`/`tmpltx`/`canvasx`, case-insensitive.
    #[must_use]
    pub fn from_ext(ext: &str) -> Option<Kind> {
        match ext.to_ascii_lowercase().as_str() {
            "paperx" => Some(Kind::Paper),
            "slidesx" => Some(Kind::Slides),
            "tmpltx" => Some(Kind::Template),
            "canvasx" => Some(Kind::Canvas),
            _ => None,
        }
    }

    /// Plain extension `paper`/`slides`/`tmplt`/`canvas`, case-insensitive.
    #[must_use]
    pub fn from_plain_ext(ext: &str) -> Option<Kind> {
        match ext.to_ascii_lowercase().as_str() {
            "paper" => Some(Kind::Paper),
            "slides" => Some(Kind::Slides),
            "tmplt" => Some(Kind::Template),
            "canvas" => Some(Kind::Canvas),
            _ => None,
        }
    }

    /// The document an import target names: `slides`, or `paper` for the rest.
    #[must_use]
    pub fn from_target(target: &str) -> Kind {
        if target == "slides" {
            Kind::Slides
        } else {
            Kind::Paper
        }
    }

    /// `paperx` / `slidesx` / `tmpltx` / `canvasx`.
    #[must_use]
    pub fn packed_ext(self) -> &'static str {
        match self {
            Kind::Paper => "paperx",
            Kind::Slides => "slidesx",
            Kind::Template => "tmpltx",
            Kind::Canvas => "canvasx",
        }
    }

    /// `paper` / `slides` / `tmplt` / `canvas`.
    #[must_use]
    pub fn plain_ext(self) -> &'static str {
        self.as_str()
    }

    /// The `mimetype` member and cloud MIME type.
    #[must_use]
    pub fn mimetype(self) -> &'static str {
        match self {
            Kind::Paper => "application/vnd.losos.paper+tar+xz",
            Kind::Slides => "application/vnd.losos.slides+tar+xz",
            Kind::Template => "application/vnd.losos.tmplt+tar+xz",
            Kind::Canvas => "application/vnd.losos.canvas+tar+xz",
        }
    }

    /// `paper` / `slides` / `tmplt` / `canvas`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Paper => "paper",
            Kind::Slides => "slides",
            Kind::Template => "tmplt",
            Kind::Canvas => "canvas",
        }
    }

    /// Whether `mimetype` is one of the four, whichever the kind.
    #[must_use]
    pub fn knows_mimetype(mimetype: &str) -> bool {
        [Kind::Paper, Kind::Slides, Kind::Template, Kind::Canvas]
            .iter()
            .any(|kind| kind.mimetype() == mimetype)
    }
}
