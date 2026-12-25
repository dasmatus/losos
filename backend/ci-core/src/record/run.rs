//! A run of a workflow, as it is made and as it is kept.

use alloc::string::String;
use losos_states::State;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get, edit(state), build)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    id: i64,
    owner: String,
    repo: String,
    private: bool,
    workflow_file: String,
    workflow_name: String,
    #[serde(skip)]
    workflow_text: String,
    number: i64,
    event: String,
    #[serde(skip)]
    event_json: String,
    sha: String,
    git_ref: String,
    title: String,
    actor: String,
    state: State,
    message: String,
    created: i64,
    started: Option<i64>,
    finished: Option<i64>,
}

/// A run as it is made.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get, with(owner, repo), build)]
pub struct NewRun<'a> {
    owner: &'a str,
    repo: &'a str,
    private: bool,
    workflow_file: &'a str,
    workflow_name: &'a str,
    workflow_text: &'a str,
    event: &'a str,
    event_json: &'a str,
    sha: &'a str,
    git_ref: &'a str,
    title: &'a str,
    actor: &'a str,
}
