//! Tying two issues together.

use crate::access::Refusal;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct NewRelation {
    kind: String,
    /// The other issue's key.
    other: String,
}

impl NewRelation {
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    #[must_use]
    pub fn other(&self) -> &str {
        &self.other
    }

    /// The other issue is not there, or not for this person to see.
    #[must_use]
    pub fn no_other(&self) -> Refusal {
        Refusal::bad(format!("There is no issue {}.", self.other))
    }

    /// Whether the issue `own` can be tied so to the issue `other`.
    ///
    /// # Errors
    /// When they are the same, or the kind is none a person may set.
    pub fn check(&self, own: i64, other: i64) -> Result<(), Refusal> {
        if other == own {
            return Err(Refusal::bad("An issue cannot be related to itself."));
        }
        if !["blocks", "blocked_by", "relates", "duplicates"].contains(&self.kind.as_str()) {
            return Err(Refusal::bad(
                "A relation is blocks, blocked_by, relates or duplicates.",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
