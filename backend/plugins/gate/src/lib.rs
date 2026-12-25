//! Whether a feature that needs an accountable edge may run now. Add-ons, the
//! Forum and the blogs open only on a primary or tertiary connection. The
//! crate reads no file: callers pass the text of [`RunFile::EdgePath`] and
//! whether [`RunFile::NoEdge`] exists to [`Gate::decide`].
#![no_std]
#![forbid(unsafe_code)]

use serde::Serialize;

mod path;

use path::PathKey;
pub use path::RunFile;

/// How the box reaches the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum Tier {
    /// Part of the main cluster, run by the official edges.
    Primary,
    /// Through a local edge gateway.
    Secondary,
    /// Straight to an official edge.
    Tertiary,
}

impl Tier {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Tertiary => "tertiary",
        }
    }

    /// Whether this tier opens the gate.
    #[must_use]
    pub fn opens(self) -> bool {
        matches!(self, Self::Primary | Self::Tertiary)
    }

    /// The tier a path file names. With no tier, lososd's own rule holds:
    /// a configured edge is tertiary, one found on the LAN secondary.
    fn named_in(text: &str) -> Result<Self, Reason> {
        match PathKey::Tier.value_in(text) {
            Some("primary") => Ok(Self::Primary),
            Some("tertiary") => Ok(Self::Tertiary),
            Some("secondary") => Ok(Self::Secondary),
            Some("") | None => Ok(match PathKey::Source.value_in(text) {
                Some("configured") => Self::Tertiary,
                _ => Self::Secondary,
            }),
            Some(_) => Err(Reason::UnknownTier),
        }
    }
}

/// Why the gate is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[repr(u8)]
pub enum Reason {
    /// No edge answers, or lososd has not chosen one yet.
    NoEdge,
    /// The box reaches the mesh only through a local edge gateway.
    SecondaryPath,
    /// The path file names a tier this build does not know.
    UnknownTier,
}

impl Reason {
    /// The value of `reason` in a 409 body.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoEdge => "noEdge",
            Self::SecondaryPath => "secondaryPath",
            Self::UnknownTier => "unknownTier",
        }
    }

    /// One sentence for a person, the `error` of a 409 body.
    #[must_use]
    pub fn sentence(self) -> &'static str {
        match self {
            Self::NoEdge => "This needs a connection to an official edge, and this box has no edge right now.",
            Self::SecondaryPath => "This needs a connection to an official edge; this box reaches the mesh through a local edge gateway.",
            Self::UnknownTier => "This needs a connection to an official edge, and this box could not tell which connection it has.",
        }
    }
}

/// The answer: open or closed, the tier found and why it is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(open, reason))]
pub struct Gate {
    open: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tier: Option<Tier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<Reason>,
}

impl Gate {
    fn closed(tier: Option<Tier>, reason: Reason) -> Self {
        Self {
            open: false,
            tier,
            reason: Some(reason),
        }
    }

    /// Decide from the path file's text (`None` when missing) and whether
    /// the no-edge marker exists. The marker wins over a stale path file.
    #[must_use]
    pub fn decide(edge_path: Option<&str>, no_edge_marker: bool) -> Self {
        let Some(text) = edge_path.filter(|_| !no_edge_marker) else {
            return Self::closed(None, Reason::NoEdge);
        };
        if PathKey::Url.value_in(text).is_none_or(str::is_empty) {
            return Self::closed(None, Reason::NoEdge);
        }
        match Tier::named_in(text) {
            Err(reason) => Self::closed(None, reason),
            Ok(tier) if tier.opens() => Self {
                open: true,
                tier: Some(tier),
                reason: None,
            },
            Ok(tier) => Self::closed(Some(tier), Reason::SecondaryPath),
        }
    }

    /// The sentence a closed gate answers with; `None` when open.
    #[must_use]
    pub fn sentence(&self) -> Option<&'static str> {
        self.reason.map(Reason::sentence)
    }

    /// The document a page draws: `{open, tier?, reason?, message?}`.
    #[must_use]
    pub fn view(&self) -> View {
        View {
            open: self.open,
            tier: self.tier.map(Tier::as_str),
            reason: self.reason.map(Reason::as_str),
            message: self.sentence(),
        }
    }
}

/// [`Gate::view`], the shape `GET` routes return and pages read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct View {
    open: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tier: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'static str>,
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
