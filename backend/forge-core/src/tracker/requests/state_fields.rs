//! A new state of a workflow, a change to one, and where a deleted one's
//! issues go.

use super::look::Look;
use crate::access::Refusal;
use crate::tracker::records::WorkflowState;
use crate::tracker::Category;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StateFields {
    name: Option<String>,
    category: Option<String>,
    color: Option<String>,
    position: Option<i64>,
    /// Where a deleted state's issues go.
    into: Option<i64>,
}

impl StateFields {
    #[must_use]
    pub fn color(&self) -> Option<&str> {
        self.color.as_deref()
    }

    #[must_use]
    pub fn position(&self) -> Option<i64> {
        self.position
    }

    /// The name, trimmed, and the category of a new state.
    ///
    /// # Errors
    /// What is wrong with its name, category or colour.
    pub fn new_state(&self) -> Result<(String, Category), Refusal> {
        let name = Look::name(self.name.as_deref(), "state")?
            .ok_or_else(|| Refusal::bad("A state needs a name."))?;
        let category = self
            .category
            .as_deref()
            .and_then(Category::parse)
            .ok_or_else(|| {
                Refusal::bad("A state is backlog, unstarted, started, done or canceled.")
            })?;
        Look::check_color(self.color.as_deref())?;
        Ok((name, category))
    }

    /// The new name of a state there is, if it changes.
    ///
    /// # Errors
    /// What is wrong with its colour or its name.
    pub fn changed_name(&self) -> Result<Option<String>, Refusal> {
        Look::check_color(self.color.as_deref())?;
        Look::name(self.name.as_deref(), "state")
    }

    /// The state of `flow` that takes the issues of the deleted state `id`:
    /// the one asked for, or another of its category.
    ///
    /// # Errors
    /// No such state, no heir, or the last of its closed kind.
    pub fn heir<'a>(
        &self,
        flow: &'a [WorkflowState],
        id: i64,
    ) -> Result<&'a WorkflowState, Refusal> {
        let gone = flow
            .iter()
            .find(|state| state.id() == id)
            .ok_or_else(|| Refusal::missing("state"))?;
        let mut others = flow.iter().filter(|state| state.id() != id);
        let alike = others
            .clone()
            .find(|state| state.category() == gone.category());
        let heir = match self.into {
            Some(into) => others.find(|state| state.id() == into),
            None => alike,
        }
        .ok_or_else(|| Refusal::bad("Say which state its issues move to."))?;
        if alike.is_none() && gone.category().closed() {
            return Err(Refusal::bad(
                "A workflow keeps one state of each closed kind.",
            ));
        }
        Ok(heir)
    }
}

#[cfg(test)]
mod tests;
