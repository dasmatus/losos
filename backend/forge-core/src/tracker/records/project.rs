//! A project with its workflow, labels and cycles.

use crate::tracker::Category;
use alloc::string::String;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(id, key, color, lead, visibility), build)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    id: i64,
    key: String,
    name: String,
    description: String,
    color: String,
    lead: Option<String>,
    /// `private`: its members and the people of its repositories;
    /// `internal`: everyone signed in to the box may read and write.
    visibility: String,
    archived: bool,
    created: String,
    updated: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(id, project_id, name), copy(category), set(category), build)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowState {
    id: i64,
    project_id: i64,
    name: String,
    category: Category,
    color: String,
    position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
#[serde(rename_all = "camelCase")]
pub struct Label {
    id: i64,
    name: String,
    color: String,
    description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(id, project_id, starts, ends), build)]
#[serde(rename_all = "camelCase")]
pub struct Cycle {
    id: i64,
    project_id: i64,
    number: i64,
    name: String,
    /// `YYYY-MM-DD`, both days inside.
    starts: String,
    ends: String,
}
