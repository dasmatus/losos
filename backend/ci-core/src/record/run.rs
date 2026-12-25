//! A run of a workflow, as it is made and as it is kept.

use alloc::string::String;
use losos_states::State;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub id: i64,
    pub owner: String,
    pub repo: String,
    pub private: bool,
    pub workflow_file: String,
    pub workflow_name: String,
    #[serde(skip)]
    pub workflow_text: String,
    pub number: i64,
    pub event: String,
    #[serde(skip)]
    pub event_json: String,
    pub sha: String,
    pub git_ref: String,
    pub title: String,
    pub actor: String,
    pub state: State,
    pub message: String,
    pub created: i64,
    pub started: Option<i64>,
    pub finished: Option<i64>,
}

/// A run as it is made.
#[derive(Debug, Clone, Copy)]
pub struct NewRun<'a> {
    pub owner: &'a str,
    pub repo: &'a str,
    pub private: bool,
    pub workflow_file: &'a str,
    pub workflow_name: &'a str,
    pub workflow_text: &'a str,
    pub event: &'a str,
    pub event_json: &'a str,
    pub sha: &'a str,
    pub git_ref: &'a str,
    pub title: &'a str,
    pub actor: &'a str,
}
