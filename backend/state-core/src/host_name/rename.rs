//! A box giving up its name for a new one.

use super::HostName;
use alloc::format;
use alloc::string::String;

/// The name given up and the one drawn in its place.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(to), new)]
pub struct Rename {
    /// The name another box holds.
    from: HostName,
    /// This box's new one.
    to: HostName,
}

impl Rename {
    /// A new name in place of `from`. `draw` is a random number.
    #[must_use]
    pub fn draw(from: HostName, draw: u64) -> Self {
        let to = from.pick_besides(draw);
        Self { from, to }
    }

    /// The line the owner reads on the rebuild that follows.
    #[must_use]
    pub fn message(&self) -> String {
        format!(
            "another box holds {}: this box is now {} ({}.local), rebuild started",
            self.from.0, self.to.0, self.to.0
        )
    }
}
