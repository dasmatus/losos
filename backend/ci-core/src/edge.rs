//! What crosses the wire between a box, the edge's job queue and LosOS Repos.

mod answer;
mod base64;
mod http;
mod path;
mod progress;
mod request;

pub use self::base64::Base64;
pub use answer::Answer;
pub use http::Head;
pub use path::{EdgeUrl, ForgePath};
pub use request::Request;

use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A job as the edge hands it to a runner.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(parts, build)]
pub struct Claimed {
    id: String,
    origin: String,
    job: EdgeSpec,
    /// The commit's tree, a gzipped tar.
    #[serde(deserialize_with = "Base64::bytes")]
    archive: Vec<u8>,
}

/// What the edge queues: the registrar's `JobSpec`, field for field.
#[derive(Debug, Clone, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(name, payload, timeout_secs), take(name, payload), build)]
#[serde(rename_all = "camelCase")]
pub struct EdgeSpec {
    name: String,
    payload: Value,
    timeout_secs: u32,
    #[serde(default)]
    repo: String,
    #[serde(default)]
    commit: String,
}

/// A job as the edge reports it back to the box that asked.
#[derive(Debug, Clone, Deserialize, PartialEq, losos_fields::Fields)]
#[fields(get, edit(state), build)]
#[serde(rename_all = "camelCase")]
pub struct EdgeJob {
    id: String,
    state: State,
    #[serde(default)]
    runner: Option<String>,
    #[serde(default)]
    exit_code: Option<i64>,
    #[serde(default)]
    outputs: Option<Map<String, Value>>,
    #[serde(default)]
    log: String,
    #[serde(default)]
    log_len: i64,
}

/// What a runner says about a job it took, to the edge or to this box.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, losos_fields::Fields)]
#[fields(get(log, exit_code, outputs), with(log, state), build)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    #[serde(default)]
    log: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    state: Option<State>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exit_code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    outputs: Option<Map<String, Value>>,
}

/// A repository as LosOS Repos describes it to Mesh CI.
#[derive(Debug, Clone, Deserialize, PartialEq, losos_fields::Fields)]
#[fields(get(private, r#ref, sha), build)]
#[serde(rename_all = "camelCase")]
pub struct RepoInfo {
    private: bool,
    default_branch: String,
    /// none, read, write or admin, for the person asked about.
    permission: String,
    /// The full ref that was resolved.
    r#ref: String,
    sha: Option<String>,
}

impl RepoInfo {
    #[must_use]
    pub fn can_read(&self) -> bool {
        self.permission != "none"
    }

    #[must_use]
    pub fn can_write(&self) -> bool {
        self.permission == "write" || self.permission == "admin"
    }
}

#[cfg(test)]
mod tests;
