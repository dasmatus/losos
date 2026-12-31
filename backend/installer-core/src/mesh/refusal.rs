//! Why another box's settings are not installed. Each reason stops the install
//! before any disk is touched.

use core::fmt::{Display, Formatter, Result};

/// The reason, with what to do about it.
#[derive(Debug, Clone, Copy)]
pub enum Refusal<'text> {
    /// Nobody named the address the settings are at.
    NoAddress,
    /// The edge did not answer for as long as the installer waits.
    Unreachable(&'text str),
    /// The signature is missing or wrong.
    BadSeal(&'text str),
    /// An Apply on a box would refuse the settings.
    FailsApply(&'text str),
}

impl Display for Refusal<'_> {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        match self {
            Self::NoAddress => out.write_str(
                "no edge handed this PC its settings: boot it from the network of an edge that installs new PCs, or run `losos-ctl install` for a box with the stock settings",
            ),
            Self::Unreachable(why) => {
                write!(out, "the edge did not hand out this box's settings ({why})")
            }
            Self::BadSeal(fault) => write!(out, "the settings were not used: {fault}"),
            Self::FailsApply(why) => write!(
                out,
                "the settings do not pass the Apply gate ({why}); fix them on the box they come from"
            ),
        }
    }
}

#[cfg(test)]
mod tests;
