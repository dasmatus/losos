//! Reading and writing `modules/overrides.nix` as text.
//!
//! Parsing is line-based on purpose: a real Nix parser would reject the
//! hand-edited files the box tolerates, and the only values that need
//! reading are scalar assignments on a single line.

use alloc::string::String;
use alloc::vec::Vec;

mod apply;
mod change;
mod line;
mod patch;
mod retired;
mod settings;
mod shape;
mod value;

pub use change::{Change, Commit};
pub use line::Line;
pub use patch::Patch;
pub use retired::Retired;
pub use shape::{Body, ShapeError};
pub use value::{HostName, TimeOfDay};

/// An `overrides.nix` body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Overrides<'a>(&'a str);

impl<'a> Overrides<'a> {
    /// The body a factory reset writes, and what a missing file reads as.
    /// Its assignments must equal the ones in `modules/overrides.nix`, or a
    /// reset changes settings nobody asked it to; a test compares the two.
    #[must_use]
    pub fn shipped() -> &'static str {
        r#"{ ... }:

{
  losos.sharingMyStorage = false;
  losos.sharingLocally = false;
  losos.hostName = "losos";
  losos.gpu.enable = false;
  losos.edgeGateway.tunnel.enable = false;
  losos.cluster.enable = false;
  losos.cluster.shareCompute = false;
  losos.cluster.computeWindow.start = "23:00";
  losos.cluster.computeWindow.end = "07:00";
  losos.hardening.malloc = false;
  losos.hardening.nosmt = false;
  losos.hardening.usbguard = false;
}
"#
    }

    /// Every assignment, statement by statement, repeats included.
    fn parsed(self) -> impl Iterator<Item = (String, String)> + 'a {
        self.0
            .lines()
            .flat_map(|line| Line::new(line).statements())
            .filter_map(|statement| Line::new(statement).assignment())
    }

    /// The value of `losos.<key>`: the first assignment of it wins.
    #[must_use]
    pub fn lookup(self, key: &str) -> Option<String> {
        self.parsed()
            .find_map(|(name, value)| (name == key).then_some(value))
    }

    /// Every `losos.<key> = <value>;` in file order, each key once, with the
    /// value [`Overrides::lookup`] reads.
    #[must_use]
    pub fn assignments(self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for (name, value) in self.parsed() {
            if !out.iter().any(|(seen, _)| *seen == name) {
                out.push((name, value));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
