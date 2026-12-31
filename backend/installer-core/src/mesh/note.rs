//! What an install with another box's settings says on the console.

use core::fmt::{Display, Formatter, Result};

/// One line of news.
#[derive(Debug, Clone, Copy)]
pub enum MeshNote<'text> {
    /// The edge at this address is about to be asked for the settings.
    Asking(&'text str),
    /// This PC's disks hold something: an admin has to accept it.
    Waiting,
    /// The settings carry a good signature.
    Signed {
        /// The box that signed them.
        signer: &'text str,
        /// The key it signed with.
        key: &'text str,
    },
    /// The staged file of this name goes into the clone.
    Laid(&'text str),
}

impl Display for MeshNote<'_> {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        match self {
            Self::Asking(address) => {
                write!(out, "autoprovision: asking for the settings at {address}")
            }
            Self::Waiting => out.write_str(
                "autoprovision: this PC's disks hold data. Accept it on the edge's page, under New PCs, to erase them and install LosOS",
            ),
            Self::Signed { signer, key } => {
                write!(out, "autoprovision: the settings are signed by {signer} ({key})")
            }
            Self::Laid(file) => write!(out, "autoprovision: {file} becomes this box's own"),
        }
    }
}

#[cfg(test)]
mod tests;
