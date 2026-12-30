//! Asking for a merge.

use super::{Field, Refusal};
use crate::records::Issue;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

/// How the base takes the head in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeStyle {
    /// A merge commit of both.
    Merge,
    /// One commit on the base.
    Squash,
    /// The head itself, when it already contains the base.
    FastForward,
}

impl MergeStyle {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            MergeStyle::Merge => "merge",
            MergeStyle::Squash => "squash",
            MergeStyle::FastForward => "fast-forward",
        }
    }

    /// # Errors
    /// That it is none of the three.
    pub fn parse(style: &str) -> Result<MergeStyle, Refusal> {
        match style {
            "merge" => Ok(MergeStyle::Merge),
            "squash" => Ok(MergeStyle::Squash),
            "fast-forward" => Ok(MergeStyle::FastForward),
            other => Err(Refusal::bad(format!(
                "\"{other}\" is not merge, squash or fast-forward."
            ))),
        }
    }
}

/// What the Merge button sends.
#[derive(Debug, Clone, Default, Deserialize, losos_fields::Fields)]
#[fields(
    get(message, delete_branch),
    with(style, head_commit_id, delete_branch)
)]
pub struct MergeAsk {
    /// `merge` (the default), `squash` or `fast-forward`.
    #[serde(default)]
    style: Option<String>,
    #[serde(default)]
    message: Option<String>,
    /// The head the person saw; the merge is refused if it moved.
    #[serde(default)]
    head_commit_id: Option<String>,
    #[serde(default)]
    delete_branch: bool,
}

impl MergeAsk {
    /// The way to merge `pull`.
    ///
    /// # Errors
    /// That it is merged or closed, or what is wrong with the request.
    pub fn check(&self, pull: &Issue) -> Result<MergeStyle, Refusal> {
        if pull.merged() {
            return Err(Refusal::conflict("The pull request is merged already."));
        }
        if pull.closed() {
            return Err(Refusal::bad("The pull request is closed. Reopen it first."));
        }
        if pull.draft() {
            return Err(Refusal::bad(
                "The pull request is a draft. Mark it ready first.",
            ));
        }
        let style = MergeStyle::parse(self.style.as_deref().unwrap_or("merge"))?;
        if let Some(message) = &self.message {
            Field::Message.fits(message)?;
        }
        Ok(style)
    }

    /// Whether the person saw `head`, the commit that would be merged.
    ///
    /// # Errors
    /// That the branch moved on meanwhile.
    pub fn saw(&self, head: &str) -> Result<(), Refusal> {
        if self
            .head_commit_id
            .as_deref()
            .is_some_and(|seen| seen != head)
        {
            return Err(Refusal::conflict(
                "New commits were pushed. Look at them, then merge.",
            ));
        }
        Ok(())
    }

    /// Whether the merged branch goes; never the repository's default one.
    #[must_use]
    pub fn drops(&self, head_branch: &str, default_branch: &str) -> bool {
        self.delete_branch && head_branch != default_branch
    }
}
