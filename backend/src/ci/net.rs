//! The two things `losos-ci` talks to: the edge's job queue (`/ci/*` on
//! the registrar, `edge/registrar/src/ci.rs`) and LosOS Repos's internal
//! socket (`crate::forge::internal`). Each is a trait, so the dispatcher
//! runs against fakes in tests.

mod artifacts;
mod config;
mod git;
mod unix;

pub use git::Git;
pub use losos_ci_core::edge::{Claimed, EdgeJob, EdgeSpec, RepoInfo, Report};
pub(crate) use unix::Unix;

use crate::edge_call::EdgeCall;
use anyhow::Context;
use losos_ci_core::edge::{Answer, Request};
use losos_edge_graph::Who;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

/// The edge's queue.
pub trait Mesh: Send + Sync {
    /// Whether there is an edge to talk to at all.
    fn reachable(&self) -> bool;
    /// # Errors
    /// When the edge cannot be reached or refuses the job.
    fn submit(&self, spec: &EdgeSpec, archive: &[u8]) -> anyhow::Result<String>;
    /// The jobs this box submitted, their logs from the offsets given.
    /// # Errors
    /// When the edge cannot be reached or answers badly.
    fn jobs(&self, wanted: &[(String, i64)]) -> anyhow::Result<Vec<EdgeJob>>;
    /// # Errors
    /// When the edge cannot be reached or refuses.
    fn cancel(&self, id: &str) -> anyhow::Result<()>;
    /// A job for this box's runner; `foreign`: other boxes' jobs too.
    /// # Errors
    /// When the edge cannot be reached or answers badly.
    fn claim(&self, foreign: bool, wait_secs: u32) -> anyhow::Result<Option<Claimed>>;
    /// Returns whether the job's box asked for it to stop.
    /// # Errors
    /// When the edge cannot be reached or refuses the report.
    fn update(&self, id: &str, report: &Report) -> anyhow::Result<bool>;
    /// Hand the edge an artifact of a job this box runs.
    /// # Errors
    /// When the edge cannot be reached or refuses.
    fn put_artifact(&self, id: &str, name: &str, data: &[u8]) -> anyhow::Result<()>;
    /// The artifacts a finished job this box sent left on the edge.
    /// # Errors
    /// When the edge cannot be reached or refuses.
    fn artifact_names(&self, id: &str) -> anyhow::Result<Vec<String>>;
    /// One of them, which leaves the edge.
    /// # Errors
    /// When the edge cannot be reached or refuses.
    fn take_artifact(&self, id: &str, name: &str) -> anyhow::Result<Vec<u8>>;
}

/// LosOS Repos.
pub trait Forge: Send + Sync {
    /// `user` may be empty (nobody); `git_ref` empty is the default branch.
    /// # Errors
    /// When LosOS Repos cannot be reached or refuses.
    fn info(&self, owner: &str, repo: &str, user: &str, git_ref: &str) -> anyhow::Result<RepoInfo>;
    /// # Errors
    /// When LosOS Repos cannot be reached or refuses.
    fn archive(&self, owner: &str, repo: &str, sha: &str) -> anyhow::Result<Vec<u8>>;
}

// ── the edge, by curl ─────────────────────────────────────────────────────

/// Where the edge is and who this box is to it.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(appliance_id))]
pub struct EdgeConfig {
    /// lososd's choice of edge (`/run/losos/edge-path.env`), read on every
    /// call because it changes when the box finds a LAN edge.
    path_file: PathBuf,
    /// lososd's marker for "no edge in reach".
    none_file: PathBuf,
    /// The configured registrar, when the path file is not there yet.
    registrar_url: String,
    appliance_id: String,
    /// The box's proxy token, as a systemd credential. `None` on a box
    /// with no edge configured: everything runs at home.
    token_file: Option<PathBuf>,
    curl: PathBuf,
}

#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Edge {
    config: EdgeConfig,
}

/// The largest answer the edge gives: a claim with a 24 MiB archive in
/// base64 and the job.
const MAX_EDGE_ANSWER: usize = 34 * 1024 * 1024;

impl Edge {
    /// One POST of `body` plus the credentials.
    pub(crate) fn post(&self, path: &str, body: Value, timeout: u32) -> anyhow::Result<Answer> {
        let url = self.config.url().context("no edge in reach")?;
        let token = self.config.token().context("this box has no edge token")?;
        let call = EdgeCall::new(
            &self.config.curl,
            &url,
            Who::new(&self.config.appliance_id, &token),
        )
        .within(timeout.into())
        .at_most(MAX_EDGE_ANSWER);
        let (code, body) = call.run("POST", path, Some(body))?;
        Ok(Answer::new(code, body))
    }

    fn ok(&self, path: &str, body: Value, timeout: u32) -> anyhow::Result<Vec<u8>> {
        let answer = self.post(path, body, timeout)?;
        if !answer.is_success() {
            anyhow::bail!(answer.refusal(path));
        }
        Ok(answer.into_body())
    }
}

impl Mesh for Edge {
    fn reachable(&self) -> bool {
        self.config.url().is_some()
    }

    fn submit(&self, spec: &EdgeSpec, archive: &[u8]) -> anyhow::Result<String> {
        let raw = self.ok("/ci/submit", Request::submit(spec, archive), 120)?;
        let v: Value = serde_json::from_slice(&raw)?;
        v["id"]
            .as_str()
            .map(str::to_string)
            .context("the edge gave no job id")
    }

    fn jobs(&self, wanted: &[(String, i64)]) -> anyhow::Result<Vec<EdgeJob>> {
        #[derive(Deserialize)]
        struct Answer {
            jobs: Vec<EdgeJob>,
        }
        let raw = self.ok("/ci/jobs", Request::jobs(wanted), 30)?;
        Ok(serde_json::from_slice::<Answer>(&raw)?.jobs)
    }

    fn cancel(&self, id: &str) -> anyhow::Result<()> {
        let answer = self.post("/ci/cancel", json!({ "id": id }), 30)?;
        // Gone already is cancelled enough.
        if answer.is_success() || answer.code() == 404 {
            Ok(())
        } else {
            anyhow::bail!(
                "the edge answered {}: {}",
                answer.code(),
                String::from_utf8_lossy(answer.body())
            )
        }
    }

    fn claim(&self, foreign: bool, wait_secs: u32) -> anyhow::Result<Option<Claimed>> {
        let wait = Request::claim_wait(wait_secs);
        let answer = self.post(
            "/ci/claim",
            json!({ "foreign": foreign, "wait": wait }),
            wait + 60,
        )?;
        match answer.code() {
            204 => Ok(None),
            200 => Ok(Some(serde_json::from_slice(answer.body())?)),
            _ => anyhow::bail!(answer.refusal("a claim")),
        }
    }

    fn update(&self, id: &str, report: &Report) -> anyhow::Result<bool> {
        let raw = self.ok("/ci/update", Request::update(id, report)?, 30)?;
        let v: Value = serde_json::from_slice(&raw)?;
        Ok(v["cancel"].as_bool().unwrap_or(false))
    }

    fn put_artifact(&self, id: &str, name: &str, data: &[u8]) -> anyhow::Result<()> {
        self.put(id, name, data)
    }
    fn artifact_names(&self, id: &str) -> anyhow::Result<Vec<String>> {
        self.names(id)
    }
    fn take_artifact(&self, id: &str, name: &str) -> anyhow::Result<Vec<u8>> {
        self.take(id, name)
    }
}

#[cfg(test)]
mod tests;
