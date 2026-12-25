//! The shapes a few writes of the tracker's store take: a project's edit,
//! a link to an issue, a saved view.

use crate::tracker::Patch;
use serde_json::Value;

/// A project's fields to change; `None` and `Keep` leave them alone.
#[derive(Default)]
pub struct ProjectEdit<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub color: Option<&'a str>,
    pub visibility: Option<&'a str>,
    pub lead: Patch<i64>,
    pub archived: Option<bool>,
}

/// A commit or pull request that names an issue.
pub struct Mention<'a> {
    pub kind: &'a str,
    pub target: &'a str,
    pub title: &'a str,
    pub closes: bool,
}

/// What a saved view holds.
pub struct ViewSpec<'a> {
    pub name: &'a str,
    pub query: &'a Value,
    pub layout: &'a str,
    pub group_by: &'a str,
    pub shared: bool,
}
