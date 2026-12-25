//! Why the mesh mirror's signature file does not vouch for its text.

use alloc::string::String;

/// Why a signature file does not vouch for a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// The commit carries no signature file at all.
    Unsigned,
    /// The file is not one this box writes; the line it stopped at.
    Malformed(&'static str),
    /// A well-formed signature by a key this box does not trust.
    Untrusted { box_name: String, key: String },
    /// The key is trusted, but the signature does not match the text.
    Forged,
}

impl core::fmt::Display for Fault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Fault::Unsigned => write!(f, "it carries no signature"),
            Fault::Malformed(line) => write!(f, "its signature file is malformed at `{line}`"),
            Fault::Untrusted { box_name, key } => write!(
                f,
                "it is signed by {box_name} with {key}, which is not in losos.autoprovision.trustedKeys"
            ),
            Fault::Forged => write!(f, "its signature does not match the text"),
        }
    }
}
