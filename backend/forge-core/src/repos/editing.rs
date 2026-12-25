//! Changing a repository.

use super::asked_visibility::AskedVisibility;
use crate::access::Refusal;
use crate::git::Ref;
use crate::records::{Repo, Visibility};
use crate::Names;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

/// What the call sends; what is left out stays as it is.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct EditRepo {
    pub name: Option<String>,
    pub description: Option<String>,
    pub private: Option<bool>,
    pub visibility: Option<String>,
    pub default_branch: Option<String>,
    /// The repository's chat room (`!id:server`), or `""` for none. lososd
    /// sets it once it has made the room (`backend/src/chat.rs`).
    pub chat_room: Option<String>,
}

impl EditRepo {
    /// The name it is to have, when that is another than it has.
    ///
    /// # Errors
    /// 422 for a name no repository can have.
    pub fn new_name(&self, repo: &Repo) -> Result<Option<&str>, Refusal> {
        self.name
            .as_deref()
            .map(str::trim)
            .filter(|name| *name != repo.name)
            .map(Names::repo)
            .transpose()
            .map_err(Refusal::bad)
    }

    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref().map(str::trim)
    }

    /// Who may read it from now on.
    ///
    /// # Errors
    /// What [`AskedVisibility::read`] refuses.
    pub fn visibility(&self) -> Result<Option<Visibility>, Refusal> {
        AskedVisibility::read(self.visibility.as_deref(), self.private)
    }

    /// The room it is to have, `Some(None)` for none any more. `takes` says
    /// whether an id is a room's.
    ///
    /// # Errors
    /// 422 for an id that is not.
    pub fn room(&self, takes: impl Fn(&str) -> bool) -> Result<Option<Option<&str>>, Refusal> {
        let room = self.chat_room.as_deref().map(str::trim);
        let room = room.map(|id| Some(id).filter(|id| !id.is_empty()));
        match room {
            Some(Some(id)) if !takes(id) => Err(Refusal::bad("That is not a chat room's ID.")),
            room => Ok(room),
        }
    }

    /// The default branch it is to have.
    ///
    /// # Errors
    /// 422 for a name git would not accept.
    pub fn branch(&self) -> Result<Option<&str>, Refusal> {
        self.default_branch
            .as_deref()
            .map(str::trim)
            .map(Names::branch)
            .transpose()
            .map_err(Refusal::bad)
    }

    /// Whether `branch` is one of the repository's `refs`.
    ///
    /// # Errors
    /// 422 when there is no such branch.
    pub fn has_branch(refs: &[Ref], branch: &str) -> Result<(), Refusal> {
        let head = Ref::head(branch);
        if refs.iter().any(|found| found.name == head) {
            Ok(())
        } else {
            Err(Refusal::bad(format!("There is no branch {branch}.")))
        }
    }
}

#[cfg(test)]
mod tests;
