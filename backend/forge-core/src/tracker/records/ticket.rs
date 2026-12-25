//! An issue of the tracker.

use super::{Label, WorkflowState};
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

/// The repository number an issue also has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RepoNumber {
    pub owner: String,
    pub name: String,
    pub number: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub id: i64,
    pub project_id: i64,
    pub key: String,
    pub number: i64,
    pub title: String,
    pub body: String,
    pub state: WorkflowState,
    pub priority: i64,
    pub estimate: Option<i64>,
    pub assignee: Option<String>,
    pub creator: String,
    pub cycle_id: Option<i64>,
    pub parent_id: Option<i64>,
    pub parent_key: Option<String>,
    pub due: Option<String>,
    pub sort: f64,
    pub repo: Option<RepoNumber>,
    #[serde(skip)]
    pub issue_id: Option<i64>,
    pub labels: Vec<Label>,
    pub comments: i64,
    /// Sub-issues: how many, and how many are over.
    pub children: i64,
    pub children_closed: i64,
    pub created: String,
    pub updated: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub canceled_at: Option<String>,
}
