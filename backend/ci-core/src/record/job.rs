//! A job of a run, as it is made and as it is kept.

use alloc::string::String;
use losos_states::State;
use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get, set(state, started), edit(state), build)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    id: i64,
    run_id: i64,
    #[serde(rename = "jobKey")]
    key: String,
    name: String,
    matrix: Map<String, Value>,
    state: State,
    /// `box`: this box's own runner. `mesh`: the edge's queue, any box.
    /// `desktop:<computer>`: a LosOS Desktop computer joined to this box.
    placement: String,
    #[serde(skip)]
    edge_id: Option<String>,
    /// The box that ran it, as the edge said; this box's id for `box`.
    runner: String,
    exit_code: Option<i64>,
    outputs: Map<String, Value>,
    #[serde(skip)]
    payload: Value,
    continue_on_error: bool,
    log_len: i64,
    created: i64,
    started: Option<i64>,
    finished: Option<i64>,
}

/// A job as it is made, in the state it starts in.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(
    get(key, name, matrix, placement, payload, continue_on_error),
    copy(state),
    with(placement),
    build
)]
pub struct NewJob<'a> {
    key: &'a str,
    name: &'a str,
    matrix: &'a Map<String, Value>,
    state: State,
    placement: &'a str,
    payload: &'a Value,
    continue_on_error: bool,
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
