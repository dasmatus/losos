//! A project with its workflow, labels and cycles.

use crate::tracker::Category;
use alloc::string::String;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub description: String,
    pub color: String,
    pub lead: Option<String>,
    /// `private`: its members and the people of its repositories;
    /// `internal`: everyone signed in to the box may read and write.
    pub visibility: String,
    pub archived: bool,
    pub created: String,
    pub updated: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowState {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub category: Category,
    pub color: String,
    pub position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Label {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cycle {
    pub id: i64,
    pub project_id: i64,
    pub number: i64,
    pub name: String,
    /// `YYYY-MM-DD`, both days inside.
    pub starts: String,
    pub ends: String,
}
