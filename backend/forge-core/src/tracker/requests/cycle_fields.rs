//! A new cycle or a change to one.

use crate::access::Refusal;
use crate::tracker::records::Cycle;
use crate::tracker::Day;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CycleFields {
    pub name: Option<String>,
    pub starts: Option<String>,
    pub ends: Option<String>,
}

impl CycleFields {
    /// The first and the last day of a new cycle.
    ///
    /// # Errors
    /// When one is missing or no day, or they are the wrong way round.
    pub fn new_days(&self) -> Result<(&str, &str), Refusal> {
        let (Some(starts), Some(ends)) = (self.starts.as_deref(), self.ends.as_deref()) else {
            return Err(Refusal::bad("A cycle has a first and a last day."));
        };
        Self::check(starts, ends)?;
        Ok((starts, ends))
    }

    /// Whether `old` can be changed so.
    ///
    /// # Errors
    /// When a day it would then have is no day, or they are the wrong way
    /// round.
    pub fn check_edit(&self, old: &Cycle) -> Result<(), Refusal> {
        Self::check(
            self.starts.as_deref().unwrap_or(&old.starts),
            self.ends.as_deref().unwrap_or(&old.ends),
        )
    }

    fn check(starts: &str, ends: &str) -> Result<(), Refusal> {
        if !Day::valid(starts) || !Day::valid(ends) {
            return Err(Refusal::bad(
                "A cycle starts and ends on a day, YYYY-MM-DD.",
            ));
        }
        if ends < starts {
            return Err(Refusal::bad("A cycle ends after it starts."));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
