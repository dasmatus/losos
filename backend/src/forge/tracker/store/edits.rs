//! The shapes a few writes of the tracker's store take: a project's edit,
//! a link to an issue, a saved view.

use crate::forge::tracker::patch::Patch;
use serde_json::Value;

/// A project's fields to change; `None` and `Keep` leave them alone.
#[derive(Default)]
pub(crate) struct ProjectEdit<'a> {
    pub(crate) name: Option<&'a str>,
    pub(crate) description: Option<&'a str>,
    pub(crate) color: Option<&'a str>,
    pub(crate) visibility: Option<&'a str>,
    pub(crate) lead: Patch<i64>,
    pub(crate) archived: Option<bool>,
}

/// A commit or pull request that names an issue.
pub(crate) struct Mention<'a> {
    pub(crate) kind: &'a str,
    pub(crate) target: &'a str,
    pub(crate) title: &'a str,
    pub(crate) closes: bool,
}

/// What a saved view holds.
pub(crate) struct ViewSpec<'a> {
    pub(crate) name: &'a str,
    pub(crate) query: &'a Value,
    pub(crate) layout: &'a str,
    pub(crate) group_by: &'a str,
    pub(crate) shared: bool,
}
