//! The shapes a few writes of the tracker's store take: a project's edit,
//! a link to an issue, a saved view.

use crate::tracker::Patch;
use serde_json::Value;

/// A project's fields to change; `None` and `Keep` leave them alone.
#[derive(Default, losos_fields::Fields)]
#[fields(get(name, color, lead, archived), with(lead, archived), parts, build)]
pub struct ProjectEdit<'a> {
    name: Option<&'a str>,
    description: Option<&'a str>,
    color: Option<&'a str>,
    visibility: Option<&'a str>,
    lead: Patch<i64>,
    archived: Option<bool>,
}

/// A commit or pull request that names an issue.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(get(kind, target, title), parts, build)]
pub struct Mention<'a> {
    kind: &'a str,
    target: &'a str,
    title: &'a str,
    closes: bool,
}

/// What a saved view holds.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(get(name, layout, group_by, shared), parts, build)]
pub struct ViewSpec<'a> {
    name: &'a str,
    query: &'a Value,
    layout: &'a str,
    group_by: &'a str,
    shared: bool,
}
