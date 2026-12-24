//! What crosses the wire between a box, the edge's job queue and LosOS Repos.

mod base64;
mod http;
mod path;
mod request;

pub use self::base64::Base64;
pub use http::Head;
pub use path::{EdgeUrl, ForgePath};
pub use request::Request;

use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A job as the edge hands it to a runner.
#[derive(Debug, Clone, Deserialize)]
pub struct Claimed {
    pub id: String,
    pub origin: String,
    pub job: EdgeSpec,
    /// The commit's tree, a gzipped tar.
    #[serde(deserialize_with = "Base64::bytes")]
    pub archive: Vec<u8>,
}

/// What the edge queues: the registrar's `JobSpec`, field for field.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeSpec {
    pub name: String,
    pub payload: Value,
    pub timeout_secs: u32,
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub commit: String,
}

/// A job as the edge reports it back to the box that asked.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EdgeJob {
    pub id: String,
    pub state: State,
    #[serde(default)]
    pub runner: Option<String>,
    #[serde(default)]
    pub exit_code: Option<i64>,
    #[serde(default)]
    pub outputs: Option<Map<String, Value>>,
    #[serde(default)]
    pub log: String,
    #[serde(default)]
    pub log_len: i64,
}

/// What a runner says about a job it took, to the edge or to this box.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    #[serde(default)]
    pub log: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outputs: Option<Map<String, Value>>,
}

impl Report {
    /// The state the job ended in, once this report says it did. Any other
    /// word is an error: the runner is done, whatever it calls it.
    #[must_use]
    pub fn ended(&self) -> Option<State> {
        self.state.map(|state| match state {
            State::Success | State::Failure | State::Cancelled => state,
            _ => State::Error,
        })
    }
}

/// A repository as LosOS Repos describes it to Mesh CI.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RepoInfo {
    pub private: bool,
    pub default_branch: String,
    /// none, read, write or admin, for the person asked about.
    pub permission: String,
    /// The full ref that was resolved.
    pub r#ref: String,
    pub sha: Option<String>,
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
