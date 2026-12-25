//! The mesh's shared configuration: the mirror a netbooted machine installs
//! from, and how the boxes keep in step afterwards.
//!
//! The mirror is a Git repository. Installed boxes sync over hivemind
//! instead, through signed copies. Neither holds a secret or a token.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};

mod mesh;
mod name;
mod path;
mod sync;

pub use mesh::Mesh;
pub use name::BoxName;
pub use path::{MirrorPath, Record};
pub use sync::{Mark, MeshPlan, SignedCopy};

/// What a look at the mirror decides for a machine about to be provisioned,
/// before any disk is touched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// The mirror yielded nothing for this machine: stop, and say why.
    Refuse,
    /// Stage the mirror's overrides, install with them, and record the box
    /// when the install is done.
    StageIn,
}

impl Stage {
    /// Provisioning is worth its destructive work only when the mirror has
    /// a shared configuration and the machine a legal name; a stock box is
    /// better installed from the ordinary stick.
    #[must_use]
    pub fn plan(overrides: Option<&str>, box_name: &str) -> Self {
        match overrides {
            Some(text) if !text.trim().is_empty() && BoxName::check(box_name).is_ok() => {
                Stage::StageIn
            }
            _ => Stage::Refuse,
        }
    }
}

/// The heads of a remote repository.
pub struct RemoteHeads;

impl RemoteHeads {
    /// `git ls-remote --heads` output as a map from branch to commit. The
    /// last line for a branch wins; any other line is skipped.
    #[must_use]
    pub fn parse(out: &str) -> BTreeMap<String, String> {
        out.lines()
            .filter_map(|line| line.split_once('\t'))
            .filter(|(sha, _)| sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()))
            .filter_map(|(sha, name)| Some((name.strip_prefix("refs/heads/")?, sha)))
            .map(|(branch, sha)| (branch.to_string(), sha.to_string()))
            .collect()
    }
}

#[cfg(test)]
mod tests;
