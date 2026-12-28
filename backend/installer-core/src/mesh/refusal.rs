//! Why a mirror's configuration is not installed. Each one stops the install
//! before any disk is touched.

use alloc::format;
use alloc::string::String;
use core::fmt::{Display, Formatter, Result};

/// The reason, with what to do about it.
#[derive(Debug, Clone, Copy)]
pub enum Refusal<'text> {
    /// The mirror did not answer.
    Unreachable {
        /// Its address.
        mirror: &'text str,
        /// What git said.
        why: &'text str,
    },
    /// It has no branch of this name.
    NoBranch {
        /// Its address.
        mirror: &'text str,
        /// The missing branch.
        branch: &'text str,
    },
    /// The branch has no settings file.
    NoSettings {
        /// The branch.
        branch: &'text str,
        /// The missing file.
        file: &'text str,
    },
    /// The medium trusts no key, so no signature could be checked.
    NoTrustedKey,
    /// The signature is missing or wrong.
    BadSeal(&'text str),
    /// The configuration does not list the key that signed it.
    SignerNotListed {
        /// The box that signed.
        signer: &'text str,
        /// Its key.
        key: &'text str,
    },
    /// An Apply on a box would refuse the settings.
    FailsApply(&'text str),
}

impl Refusal<'_> {
    /// Whether the settings trust the key that signed them, so the box they
    /// install goes on taking that box's word.
    #[must_use]
    pub fn lists_signer(settings: &[(String, String)], key: &str) -> bool {
        let quoted = format!("\"{key}\"");
        settings
            .iter()
            .any(|(name, value)| name == "autoprovision.trustedKeys" && value.contains(&quoted))
    }
}

impl Display for Refusal<'_> {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        match self {
            Self::Unreachable { mirror, why } => write!(
                out,
                "the mesh mirror {mirror} could not be reached ({why}): losos-install cannot learn what the mesh runs"
            ),
            Self::NoBranch { mirror, branch } => write!(
                out,
                "the mirror {mirror} has no branch {branch}: nothing to provision from. It is made by the first mesh box's sync (losos.autoprovision.enable), or `losos-ctl install` installs a stock box"
            ),
            Self::NoSettings { branch, file } => write!(
                out,
                "the mirror's {branch} has no {file}: the mesh's shared configuration is missing - let a box's mesh sync seed it"
            ),
            Self::NoTrustedKey => out.write_str(
                "no mesh key to check the mirror's signature with: pass --mesh-key ed25519:<key> (the `key` of a mesh box's GET /api/config mesh), or build the medium with LOSOS_MESH_KEYS"
            ),
            Self::BadSeal(fault) => write!(
                out,
                "the mesh's shared configuration was not provisioned: {fault}"
            ),
            Self::SignerNotListed { signer, key } => write!(
                out,
                "the mesh's configuration is signed by {signer} with {key}, which its own losos.autoprovision.trustedKeys does not list: the box would refuse every later change from it. Add the key on that box and provision again"
            ),
            Self::FailsApply(why) => write!(
                out,
                "the mesh's shared configuration does not pass the Apply gate ({why}); fix it in a mesh box clone, push, and provision again"
            ),
        }
    }
}

#[cfg(test)]
mod tests;
