//! A view to save, or a change to a saved one.

use super::look::Look;
use crate::access::Refusal;
use crate::tracker::records::{View, ViewSpec};
use crate::tracker::Filter;
use alloc::string::String;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ViewFields {
    name: Option<String>,
    query: Option<Filter>,
    layout: Option<String>,
    group_by: Option<String>,
    shared: Option<bool>,
}

impl ViewFields {
    /// The name a view gets, trimmed, if one was sent.
    ///
    /// # Errors
    /// What is wrong with its name, layout or grouping.
    pub fn check(&self) -> Result<Option<String>, Refusal> {
        let name = Look::name(self.name.as_deref(), "view")?;
        if !matches!(self.layout.as_deref(), None | Some("list" | "board")) {
            return Err(Refusal::bad("A view is a list or a board."));
        }
        if !matches!(
            self.group_by.as_deref(),
            None | Some("state" | "assignee" | "priority" | "project" | "cycle" | "none")
        ) {
            return Err(Refusal::bad(
                "A view groups by state, assignee, priority, project, cycle or none.",
            ));
        }
        Ok(name)
    }

    /// The name of a new view.
    ///
    /// # Errors
    /// What [`ViewFields::check`] says, or that it has none.
    pub fn new_name(&self) -> Result<String, Refusal> {
        self.check()?
            .ok_or_else(|| Refusal::bad("A view needs a name."))
    }

    /// The filter of a new view, as it is kept.
    #[must_use]
    pub fn new_query(&self) -> Value {
        Self::kept(&self.query.clone().unwrap_or_default())
    }

    /// The filter `old` has afterwards.
    #[must_use]
    pub fn changed_query(&self, old: &View) -> Value {
        self.query
            .as_ref()
            .map_or_else(|| old.query().clone(), Self::kept)
    }

    fn kept(query: &Filter) -> Value {
        serde_json::to_value(query).unwrap_or(Value::Null)
    }

    /// The new view called `name`.
    #[must_use]
    pub fn new_spec<'a>(&'a self, name: &'a str, query: &'a Value) -> ViewSpec<'a> {
        ViewSpec::build()
            .name(name)
            .query(query)
            .layout(self.layout.as_deref().unwrap_or("list"))
            .group_by(self.group_by.as_deref().unwrap_or("state"))
            .shared(self.shared.unwrap_or(false))
            .done()
    }

    /// `old`, called `name`, with what was sent in place of what it had.
    #[must_use]
    pub fn changed_spec<'a>(
        &'a self,
        old: &'a View,
        name: Option<&'a str>,
        query: &'a Value,
    ) -> ViewSpec<'a> {
        ViewSpec::build()
            .name(name.unwrap_or(old.name()))
            .query(query)
            .layout(self.layout.as_deref().unwrap_or(old.layout()))
            .group_by(self.group_by.as_deref().unwrap_or(old.group_by()))
            .shared(self.shared.unwrap_or(old.shared()))
            .done()
    }
}

#[cfg(test)]
mod tests;
