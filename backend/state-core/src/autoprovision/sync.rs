//! Whose configuration wins: the box's own or the mesh's.

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// What the box recorded the last time it and the mesh agreed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(sha, pushed_at, at), with, build)]
#[serde(rename_all = "camelCase", default)]
pub struct Mark {
    /// The signed copy the mark corresponds to.
    sha: String,
    /// This box's own overrides.nix text at that moment.
    text: String,
    /// Seconds since the epoch, this box's own last push. `None`: the mark is
    /// a take, or was recorded before pushes were counted.
    #[serde(default)]
    pushed_at: Option<i64>,
    /// The signed time of the configuration the mark records, taken or
    /// pushed: a take signed earlier is a rollback and refused. `None` on a
    /// mark from before signatures.
    #[serde(default)]
    at: Option<i64>,
}

/// The mesh's newest signed copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(text), with(text), build)]
pub struct SignedCopy<'a> {
    /// Its settings.
    text: &'a str,
    /// Its digest.
    sha: &'a str,
    /// When it was signed, in seconds since the epoch.
    at: i64,
}

/// What one look at the mesh asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshPlan {
    /// Neither side changed: the caller still refreshes the mark.
    Nothing,
    /// The mesh holds something this box has not seen: take it.
    Take,
    /// It is this box's word to give the mesh.
    Push,
}

impl MeshPlan {
    /// Decide from the box's text, the mesh's copy and the mark. With no
    /// copy the box seeds the mesh; with no mark it falls in line. Else only
    /// what changed since the mark counts, and when both sides did, the
    /// later signed time wins.
    #[must_use]
    pub fn decide(local: &str, remote: Option<SignedCopy<'_>>, mark: Option<&Mark>) -> Self {
        let Some(remote) = remote else {
            return MeshPlan::Push;
        };
        let Some(mark) = mark else {
            return if local == remote.text {
                MeshPlan::Nothing
            } else {
                MeshPlan::Take
            };
        };
        let newer = remote.at > mark.pushed_at.unwrap_or(0);
        match (local != mark.text, remote.sha != mark.sha) {
            (false, false) => MeshPlan::Nothing,
            (false, true) => MeshPlan::Take,
            (true, true) if newer => MeshPlan::Take,
            (true, _) => MeshPlan::Push,
        }
    }

    /// The subject and body a take commits in the box's own repository: the
    /// History pane reads it as an ordinary commit.
    #[must_use]
    pub fn take_message() -> (&'static str, &'static str) {
        (
            "autoprovision: took the mesh's configuration",
            "The mesh's newest signed modules/overrides.nix, through the Apply gates.",
        )
    }
}
