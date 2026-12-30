//! Changing a pull request.

use super::{Field, NewPull, Refusal, Rights};
use crate::names::Names;
use crate::records::Issue;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

/// What the page sends; what is left out stays as it is.
#[derive(Debug, Clone, Default, Deserialize, losos_fields::Fields)]
#[fields(get(body, base), with(title, base, state, draft))]
pub struct EditPull {
    title: Option<String>,
    body: Option<String>,
    base: Option<String>,
    /// `open` or `closed`.
    state: Option<String>,
    /// Back to a draft, or ready.
    draft: Option<bool>,
}

/// Which way a pull request is turned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    Close,
    Reopen,
}

impl EditPull {
    /// Whether this person may make this change to `pull`.
    ///
    /// # Errors
    /// That they may not, that it is merged, or what is wrong with a text.
    pub fn check(&self, pull: &Issue, who: Rights<'_>) -> Result<(), Refusal> {
        who.edit(pull)?;
        if pull.merged() {
            return Err(Refusal::bad("The pull request is merged."));
        }
        if let Some(title) = &self.title {
            Field::Title.filled(title)?;
        }
        if let Some(body) = &self.body {
            Field::Description.fits(body)?;
        }
        Ok(())
    }

    /// The branch it is to go into, when that changes.
    ///
    /// # Errors
    /// That git would not accept the name.
    pub fn new_base(&self) -> Result<Option<&str>, Refusal> {
        self.base
            .as_deref()
            .map(Names::branch)
            .transpose()
            .map_err(Refusal::bad)
    }

    /// Whether `pull` can go into `base`.
    ///
    /// # Errors
    /// That it comes from there.
    pub fn goes_into(pull: &Issue, base: &str) -> Result<(), Refusal> {
        if pull.head_branch().as_deref() == Some(base) {
            return Err(NewPull::same_branch());
        }
        Ok(())
    }

    /// The new title as it is kept.
    #[must_use]
    pub fn new_title(&self) -> Option<&str> {
        self.title.as_deref().map(str::trim)
    }

    /// Whether `pull` becomes a draft or ready; `None` when it stays.
    #[must_use]
    pub fn new_draft(&self, pull: &Issue) -> Option<bool> {
        self.draft.filter(|draft| *draft != pull.draft())
    }

    /// Whether its title or its description is written anew.
    #[must_use]
    pub fn rewrites(&self) -> bool {
        self.title.is_some() || self.body.is_some()
    }

    /// Whether `pull` is to be closed or opened again; `None` when it is
    /// that way already.
    ///
    /// # Errors
    /// That `state` is neither.
    pub fn turn(&self, pull: &Issue) -> Result<Option<Turn>, Refusal> {
        match self.state.as_deref() {
            Some("closed") if !pull.closed() => Ok(Some(Turn::Close)),
            Some("open") if pull.closed() => Ok(Some(Turn::Reopen)),
            None | Some("open" | "closed") => Ok(None),
            Some(other) => Err(Refusal::bad(format!("\"{other}\" is not open or closed."))),
        }
    }
}
