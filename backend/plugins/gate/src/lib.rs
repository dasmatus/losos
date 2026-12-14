//! The connection gate: whether a feature that needs an accountable edge may
//! run on this box right now.
//!
//! Community add-ons, the Forum and the blogs open only while the box reaches
//! an official edge straight (the tertiary connection) or is part of the main
//! cluster (the primary one). A box behind a local edge gateway (secondary)
//! and a box with no edge at all may look but not act.
//!
//! The inputs are the two files lososd keeps on `/run`: the edge path env
//! file ([`PATH_FILE`], `LOSOS_EDGE_PATH_TIER=...`) and the marker it writes
//! when no edge answers ([`NONE_FILE`]). The crate reads neither: lososd and
//! its binaries read them with `std::fs`, a plugin through its `files`
//! import with `{ "path": "/run/losos", "access": "ro" }` in its manifest.
//! Both then call [`gate`], so every feature closes for the same reasons.

use serde::Serialize;

/// The edge path lososd writes, in systemd `EnvironmentFile=` syntax.
pub const PATH_FILE: &str = "/run/losos/edge-path.env";
/// Present while lososd found no edge to dial.
pub const NONE_FILE: &str = "/run/losos/edge-none";
/// The directory a plugin lists in its manifest to read both.
pub const RUN_DIR: &str = "/run/losos";

/// How the box reaches the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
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
}

/// Why the gate is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Gate {
    pub open: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<Tier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
}

impl Gate {
    fn closed(tier: Option<Tier>, reason: Reason) -> Self {
        Self {
            open: false,
            tier,
            reason: Some(reason),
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
    pub open: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<&'static str>,
}

fn env_value<'a>(env: &'a str, key: &str) -> Option<&'a str> {
    env.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| v.trim().trim_matches('"'))
}

/// Decide from the path file's text (`None` when it does not exist) and
/// whether the no-edge marker exists.
///
/// The marker wins over a stale path file. A path without a tier keeps the
/// rule lososd reads it by (`edge::path_from_env`): a configured edge is
/// tertiary, one found on the LAN secondary.
#[must_use]
pub fn gate(path_env: Option<&str>, none_marker: bool) -> Gate {
    if none_marker {
        return Gate::closed(None, Reason::NoEdge);
    }
    let Some(env) = path_env else {
        return Gate::closed(None, Reason::NoEdge);
    };
    if env_value(env, "LOSOS_EDGE_PATH_URL").is_none_or(str::is_empty) {
        return Gate::closed(None, Reason::NoEdge);
    }
    let tier = match env_value(env, "LOSOS_EDGE_PATH_TIER") {
        Some("primary") => Tier::Primary,
        Some("tertiary") => Tier::Tertiary,
        Some("secondary") => Tier::Secondary,
        Some("") | None => match env_value(env, "LOSOS_EDGE_PATH_SOURCE") {
            Some("configured") => Tier::Tertiary,
            _ => Tier::Secondary,
        },
        Some(_) => return Gate::closed(None, Reason::UnknownTier),
    };
    if tier.opens() {
        Gate {
            open: true,
            tier: Some(tier),
            reason: None,
        }
    } else {
        Gate::closed(Some(tier), Reason::SecondaryPath)
    }
}

#[cfg(test)]
mod tests;
