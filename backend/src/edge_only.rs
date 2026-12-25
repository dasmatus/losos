//! Features that work only through a `LosOS` edge, and are not among the
//! sharing settings of [`crate::edge::check_gate`].

use crate::edge::EdgeStatus;
use crate::overrides::lookup_nix;

/// Refused: such a feature was being turned on with no edge in reach. A 409
/// in the HTTP layer; the message is the sentence the owner reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("no edge gateway is reachable from this box, so {} cannot be turned on: {} works only through an edge.", .0.setting(), .0.title())]
pub(crate) struct EdgeOnlyRefused(EdgeOnly);

impl EdgeOnlyRefused {
    /// The setting that was refused, in its `losos.*` spelling.
    pub(crate) fn setting(self) -> &'static str {
        self.0.setting()
    }
}

/// One feature that needs an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EdgeOnly {
    T3Code,
}

impl EdgeOnly {
    fn all() -> [Self; 1] {
        [Self::T3Code]
    }

    fn title(self) -> &'static str {
        match self {
            Self::T3Code => "T3 Code",
        }
    }

    fn setting(self) -> &'static str {
        match self {
            Self::T3Code => "losos.t3code.enable",
        }
    }

    fn is_on(self, overrides: &str) -> bool {
        let key = self.setting().trim_start_matches("losos.");
        lookup_nix(key, overrides).is_some_and(|value| value == "true")
    }

    /// `Ok` unless `after` turns one of these features on while no edge
    /// answers. One already on passes, so a box can always be changed and
    /// the feature switched off.
    ///
    /// # Errors
    /// Names the first feature that cannot be turned on.
    pub(crate) fn check(
        before: &str,
        after: &str,
        edge: &EdgeStatus,
    ) -> Result<(), EdgeOnlyRefused> {
        if edge.reachable {
            return Ok(());
        }
        Self::all()
            .into_iter()
            .find(|feature| feature.is_on(after) && !feature.is_on(before))
            .map_or(Ok(()), |feature| Err(EdgeOnlyRefused(feature)))
    }
}

#[cfg(test)]
mod tests;
