//! Opening a pull request.

use super::{Field, Refusal};
use crate::names::Names;
use crate::records::Issue;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

/// What the page that opens one sends.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(body, head, base, draft), build)]
pub struct NewPull {
    title: String,
    #[serde(default)]
    body: String,
    head: String,
    base: String,
    /// Not ready to be reviewed or merged yet.
    #[serde(default)]
    draft: bool,
}

impl NewPull {
    /// The title as it is kept, once the request makes sense on its own.
    ///
    /// # Errors
    /// What is wrong with its texts or its two branch names.
    pub fn check(&self) -> Result<&str, Refusal> {
        let title = self.title.trim();
        Field::Title.filled(title)?;
        Field::Description.fits(&self.body)?;
        for branch in [&self.head, &self.base] {
            Names::branch(branch).map_err(Refusal::bad)?;
        }
        if self.head == self.base {
            return Err(Self::same_branch());
        }
        Ok(title)
    }

    /// The two branches are one.
    pub(super) fn same_branch() -> Refusal {
        Refusal::bad("The two branches are the same branch.")
    }

    /// The base holds everything the head has.
    #[must_use]
    pub fn nothing_new(&self) -> Refusal {
        Refusal::bad(format!(
            "{} has nothing that {} does not have already.",
            self.head, self.base
        ))
    }

    /// Whether one of the `open` pull requests asks for the same.
    ///
    /// # Errors
    /// Which one does.
    pub fn is_first(&self, open: &[Issue]) -> Result<(), Refusal> {
        let same = open.iter().find(|pull| {
            pull.head_branch().as_deref() == Some(self.head.as_str())
                && pull.base_branch().as_deref() == Some(self.base.as_str())
        });
        match same {
            Some(same) => Err(Refusal::conflict(format!(
                "Pull request #{} already asks for this.",
                same.number()
            ))),
            None => Ok(()),
        }
    }
}
