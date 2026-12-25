//! A job of a run, as it is made and as it is kept.

use alloc::string::String;
use losos_states::State;
use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: i64,
    pub run_id: i64,
    pub job_key: String,
    pub name: String,
    pub matrix: Map<String, Value>,
    pub state: State,
    /// `box`: this box's own runner. `mesh`: the edge's queue, any box.
    /// `desktop:<computer>`: a LosOS Desktop computer joined to this box.
    pub placement: String,
    #[serde(skip)]
    pub edge_id: Option<String>,
    /// The box that ran it, as the edge said; this box's id for `box`.
    pub runner: String,
    pub exit_code: Option<i64>,
    pub outputs: Map<String, Value>,
    #[serde(skip)]
    pub payload: Value,
    pub continue_on_error: bool,
    pub log_len: i64,
    pub created: i64,
    pub started: Option<i64>,
    pub finished: Option<i64>,
}

/// A job as it is made, in the state it starts in.
#[derive(Debug, Clone, Copy)]
pub struct NewJob<'a> {
    pub key: &'a str,
    pub name: &'a str,
    pub matrix: &'a Map<String, Value>,
    pub state: State,
    pub placement: &'a str,
    pub payload: &'a Value,
    pub continue_on_error: bool,
}

impl<'a> NewJob<'a> {
    /// A job that never runs: `skipped` or `error`, named by its key.
    #[must_use]
    pub fn bare(key: &'a str, state: State, matrix: &'a Map<String, Value>) -> Self {
        NewJob {
            key,
            name: key,
            matrix,
            state,
            placement: "",
            payload: &Value::Null,
            continue_on_error: false,
        }
    }
}

impl Job {
    /// The object in a column of JSON; an empty one for anything else.
    #[must_use]
    pub fn object(text: &str) -> Map<String, Value> {
        match serde_json::from_str(text) {
            Ok(Value::Object(object)) => object,
            _ => Map::new(),
        }
    }
}

#[cfg(test)]
mod tests;
