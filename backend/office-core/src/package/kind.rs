//! Which native document a packed file holds.

use serde::{Deserialize, Serialize};

/// Which native LosOS Office document a packed file holds.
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
}

impl Kind {
    /// Packed extension `paperx`/`slidesx`/`tmpltx`, case-insensitive.
    #[must_use]
    pub fn from_ext(ext: &str) -> Option<Kind> {
        match ext.to_ascii_lowercase().as_str() {
            "paperx" => Some(Kind::Paper),
            "slidesx" => Some(Kind::Slides),
            "tmpltx" => Some(Kind::Template),
            _ => None,
        }
    }

    /// Plain extension `paper`/`slides`/`tmplt`, case-insensitive.
    #[must_use]
    pub fn from_plain_ext(ext: &str) -> Option<Kind> {
        match ext.to_ascii_lowercase().as_str() {
            "paper" => Some(Kind::Paper),
            "slides" => Some(Kind::Slides),
            "tmplt" => Some(Kind::Template),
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

    /// `paperx` / `slidesx` / `tmpltx`.
    #[must_use]
    pub fn packed_ext(self) -> &'static str {
        match self {
            Kind::Paper => "paperx",
            Kind::Slides => "slidesx",
            Kind::Template => "tmpltx",
        }
    }

    /// `paper` / `slides` / `tmplt`.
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
        }
    }

    /// `paper` / `slides` / `tmplt`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Paper => "paper",
            Kind::Slides => "slides",
            Kind::Template => "tmplt",
        }
    }

    /// Whether `mimetype` is one of the three, whichever the kind.
    #[must_use]
    pub fn knows_mimetype(mimetype: &str) -> bool {
        [Kind::Paper, Kind::Slides, Kind::Template]
            .iter()
            .any(|kind| kind.mimetype() == mimetype)
    }
}
