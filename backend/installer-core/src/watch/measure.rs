//! How far a step's long command has come, in the command's own numbers:
//! the progress line git and nix redraw on the terminal.

use super::Ansi;
use serde::{Deserialize, Serialize};

/// What a [`Measure`] counts.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Bytes,
    Objects,
}

/// `done` of `total`, as the running command last said.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Measure {
    unit: Unit,
    done: u64,
    total: u64,
}

impl Measure {
    /// The last progress line in a stretch of terminal output, if any.
    #[must_use]
    pub fn last_in(output: &str) -> Option<Self> {
        output.rsplit(['\r', '\n']).find_map(Self::parse)
    }

    /// One redraw of git's or nix's progress line.
    #[must_use]
    pub fn parse(line: &str) -> Option<Self> {
        let clean = Ansi::strip_ansi(line);
        Self::nix(&clean).or_else(|| Self::git(&clean))
    }

    /// Whether a later reading replaces this one. Nix opens with small
    /// copies and only then learns the system's size, and draws small ones
    /// again at the end, so the largest total is the step's.
    #[must_use]
    pub fn gives_way_to(&self, next: &Self) -> bool {
        self.unit != next.unit || next.total >= self.total
    }

    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.done >= self.total
    }

    /// `[2/7/63 copied (45.0/418.0 MiB), 4.5/53.8 MiB DL] …`; a finished
    /// copy says one amount.
    fn nix(line: &str) -> Option<Self> {
        let (_, rest) = line
            .trim_start()
            .strip_prefix('[')?
            .split_once("copied (")?;
        let (amounts, _) = rest.split_once(')')?;
        let (done, total) = amounts.split_once('/').unwrap_or((amounts, amounts));
        let (_, shared) = Self::amount(total)?;
        let shared = shared?;
        let bytes = |text: &str| {
            let (tenths, scale) = Self::amount(text)?;
            Some(tenths.checked_mul(scale.unwrap_or(shared))? / 10)
        };
        Self::some(Unit::Bytes, bytes(done)?, bytes(total)?)
    }

    /// `Receiving objects:  45% (120/266), 1.2 MiB | 2.0 MiB/s`.
    fn git(line: &str) -> Option<Self> {
        let rest = line.trim_start().strip_prefix("Receiving objects:")?;
        let (counts, _) = rest.split_once('(')?.1.split_once(')')?;
        let (done, total) = counts.split_once('/')?;
        Self::some(Unit::Objects, done.parse().ok()?, total.parse().ok()?)
    }

    fn some(unit: Unit, done: u64, total: u64) -> Option<Self> {
        (total > 0).then_some(Self { unit, done, total })
    }

    /// `45.0 MiB` as tenths and the unit's size, or `None` for a bare number.
    fn amount(text: &str) -> Option<(u64, Option<u64>)> {
        let mut words = text.split_whitespace();
        let (whole, tenth) = words.next()?.split_once('.')?;
        let tenths = whole
            .parse::<u64>()
            .ok()?
            .checked_mul(10)?
            .checked_add(tenth.parse::<u8>().ok().filter(|t| *t < 10)?.into())?;
        let scale = match words.next() {
            None => None,
            Some("KiB") => Some(1 << 10),
            Some("MiB") => Some(1 << 20),
            Some("GiB") => Some(1 << 30),
            Some("TiB") => Some(1 << 40),
            Some(_) => return None,
        };
        Some((tenths, scale))
    }
}

#[cfg(test)]
mod tests;
