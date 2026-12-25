//! An issue of the tracker.

use super::{Label, WorkflowState};
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

/// The repository number an issue also has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct RepoNumber {
    owner: String,
    name: String,
    number: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(
    get(
        id,
        project_id,
        key,
        title,
        body,
        state,
        priority,
        assignee,
        creator,
        cycle_id,
        parent_id,
        parent_key,
        due,
        sort,
        repo,
        labels,
        comments,
        children,
        created,
        updated,
        completed_at
    ),
    set(project_id, title, body, assignee, parent_id, due, labels),
    edit(state),
    with(project_id, state, assignee),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    id: i64,
    project_id: i64,
    key: String,
    number: i64,
    title: String,
    body: String,
    state: WorkflowState,
    priority: i64,
    estimate: Option<i64>,
    assignee: Option<String>,
    creator: String,
    cycle_id: Option<i64>,
    parent_id: Option<i64>,
    parent_key: Option<String>,
    due: Option<String>,
    sort: f64,
    repo: Option<RepoNumber>,
    #[serde(skip)]
    issue_id: Option<i64>,
    labels: Vec<Label>,
    comments: i64,
    /// Sub-issues: how many, and how many are over.
    children: i64,
    children_closed: i64,
    created: String,
    updated: String,
    started_at: Option<String>,
    completed_at: Option<String>,
    canceled_at: Option<String>,
}
