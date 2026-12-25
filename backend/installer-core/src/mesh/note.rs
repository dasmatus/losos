//! What an install from the mesh says on the console.

use core::fmt::{Display, Formatter, Result};

/// One line of news.
#[derive(Debug, Clone, Copy)]
pub enum MeshNote<'text> {
    /// The configuration is about to be read from this mirror.
    Reading(&'text str),
    /// It carries a good signature.
    Signed {
        /// The box that signed it.
        signer: &'text str,
        /// The key it signed with.
        key: &'text str,
    },
    /// The staged file of this name goes into the clone.
    Laid(&'text str),
    /// The box is on the mirror.
    Recorded {
        /// The box's name there.
        name: &'text str,
        /// The folder of the boxes.
        folder: &'text str,
    },
    /// It is not, for this reason. The install is done either way.
    NotRecorded(&'text str),
}

impl Display for MeshNote<'_> {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        match self {
            Self::Reading(mirror) => write!(
                out,
                "autoprovision: reading the mesh's configuration from {mirror}"
            ),
            Self::Signed { signer, key } => write!(
                out,
                "autoprovision: the mesh's configuration is signed by {signer} ({key})"
            ),
            Self::Laid(file) => write!(out, "autoprovision: {file} becomes this box's own"),
            Self::Recorded { name, folder } => {
                write!(out, "autoprovision: {name} is on the mirror under {folder}/")
            }
            Self::NotRecorded(why) => write!(
                out,
                "autoprovision: warning: the box did not register on the mirror ({why}); the running box's mesh sync shows it later"
            ),
        }
    }
}

#[cfg(test)]
mod tests;
