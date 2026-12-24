//! The bodies a box posts to the edge's queue and a runner to its daemon.

use super::{Base64, EdgeSpec, Report};
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// The JSON of each request, without the credentials.
pub struct Request;

impl Request {
    /// A job for the queue, with the commit's files.
    #[must_use]
    pub fn submit(spec: &EdgeSpec, archive: &[u8]) -> Value {
        json!({ "job": spec, "archive": Base64::encode(archive) })
    }

    /// The jobs asked about, each log from the offset given.
    #[must_use]
    pub fn jobs(wanted: &[(String, i64)]) -> Value {
        let jobs: Vec<Value> = wanted
            .iter()
            .map(|(id, from)| json!({ "id": id, "logFrom": from }))
            .collect();
        json!({ "jobs": jobs })
    }

    /// The seconds a claim waits at the edge, which allows no more than 25.
    #[must_use]
    pub fn claim_wait(asked: u32) -> u32 {
        asked.min(25)
    }

    /// A runner's report about the job `id`.
    /// # Errors
    /// When the report does not become JSON.
    pub fn update(id: &str, report: &Report) -> Result<Value, serde_json::Error> {
        let mut body = serde_json::to_value(report)?;
        body["id"] = json!(id);
        Ok(body)
    }

    /// The same report for the runner's own daemon, which also takes the
    /// kind of the job.
    /// # Errors
    /// When the report does not become JSON.
    pub fn report(kind: &str, id: &str, report: &Report) -> Result<Value, serde_json::Error> {
        let mut body = serde_json::to_value(report)?;
        body["kind"] = json!(kind);
        body["id"] = json!(id);
        Ok(body)
    }

    /// An artifact of the job `id` for the edge.
    #[must_use]
    pub fn artifact(id: &str, name: &str, data: &[u8]) -> Value {
        json!({ "id": id, "name": name, "data": Base64::encode(data) })
    }

    /// An artifact of a job for the runner's own daemon.
    #[must_use]
    pub fn keep(kind: &str, id: &str, name: &str, data: &[u8]) -> Value {
        json!({ "kind": kind, "id": id, "name": name, "data": Base64::encode(data) })
    }
}
