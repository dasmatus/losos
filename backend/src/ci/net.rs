//! The two things `losos-ci` talks to: the edge's job queue (`/ci/*` on
//! the registrar, `edge/registrar/src/ci.rs`) and LosOS Repos's internal
//! socket (`crate::forge::internal`). Each is a trait, so the dispatcher
//! runs against fakes in tests.

mod artifacts;
mod git;

pub use git::Git;
pub use losos_ci_core::edge::{Claimed, EdgeJob, EdgeSpec, RepoInfo, Report};

use anyhow::Context;
use losos_ci_core::edge::{EdgeUrl, Head, Request};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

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
#[derive(Debug, Clone)]
pub struct EdgeConfig {
    /// lososd's choice of edge (`/run/losos/edge-path.env`), read on every
    /// call because it changes when the box finds a LAN edge.
    pub path_file: PathBuf,
    /// lososd's marker for "no edge in reach".
    pub none_file: PathBuf,
    /// The configured registrar, when the path file is not there yet.
    pub registrar_url: String,
    pub appliance_id: String,
    /// The box's proxy token, as a systemd credential. `None` on a box
    /// with no edge configured: everything runs at home.
    pub token_file: Option<PathBuf>,
}

impl EdgeConfig {
    fn token(&self) -> Option<String> {
        let path = self.token_file.as_ref()?;
        let token = std::fs::read_to_string(path).ok()?;
        let token = token.trim();
        (!token.is_empty()).then(|| token.to_string())
    }

    /// From `LOSOS_CI_*`, set by modules/ci.nix. The token is a systemd
    /// credential, so only this service reads it.
    #[must_use]
    pub fn from_env() -> Option<EdgeConfig> {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        let token_file = std::env::var_os("CREDENTIALS_DIRECTORY")
            .map(|dir| PathBuf::from(dir).join("edge-token"))
            .filter(|p| p.exists())
            .or_else(|| var("LOSOS_CI_TOKEN_FILE").map(PathBuf::from));
        Some(EdgeConfig {
            path_file: var("LOSOS_EDGE_PATH_FILE")
                .unwrap_or_else(|| "/run/losos/edge-path.env".into())
                .into(),
            none_file: var("LOSOS_EDGE_NONE_FILE")
                .unwrap_or_else(|| "/run/losos/edge-none".into())
                .into(),
            registrar_url: var("LOSOS_CI_REGISTRAR_URL").unwrap_or_default(),
            appliance_id: var("LOSOS_CI_APPLIANCE_ID")?,
            token_file,
        })
    }

    /// The registrar to call now, or `None` with no edge in reach.
    pub(crate) fn url(&self) -> Option<String> {
        if self.none_file.exists() || self.token().is_none() {
            return None;
        }
        let path_file = std::fs::read_to_string(&self.path_file).ok();
        EdgeUrl::choose(path_file.as_deref(), &self.registrar_url)
    }
}

pub struct Edge {
    pub config: EdgeConfig,
}

/// The largest answer the edge gives: a claim with a 24 MiB archive in
/// base64 and the job.
const MAX_EDGE_ANSWER: usize = 34 * 1024 * 1024;

impl Edge {
    /// One POST of `body` plus the credentials. The body goes to curl on
    /// stdin, so the token is never in an argument vector.
    fn post(&self, path: &str, mut body: Value, timeout: u32) -> anyhow::Result<(u16, Vec<u8>)> {
        let url = self.config.url().context("no edge in reach")?;
        let token = self.config.token().context("this box has no edge token")?;
        body["appliance_id"] = json!(self.config.appliance_id);
        body["token"] = json!(token);
        let body = serde_json::to_vec(&body)?;
        let mut child = Command::new("curl")
            .args(["--silent", "--show-error", "--max-redirs", "0"])
            .args(["--proto", "=https,http"])
            .args(["--max-time", &timeout.to_string()])
            .args(["--max-filesize", &MAX_EDGE_ANSWER.to_string()])
            .args(["--header", "Content-Type: application/json"])
            .args(["--data-binary", "@-"])
            .args(["--write-out", "\n%{http_code}"])
            .arg(format!("{url}{path}"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("running curl")?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(&body)
                .context("sending the request to curl")?;
        }
        let out = child.wait_with_output()?;
        if !out.status.success() {
            anyhow::bail!(
                "the edge did not answer: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        let mut raw = out.stdout;
        let cut = raw
            .iter()
            .rposition(|b| *b == b'\n')
            .context("curl gave no status")?;
        let code = std::str::from_utf8(&raw[cut + 1..])?.trim().parse()?;
        raw.truncate(cut);
        Ok((code, raw))
    }

    fn ok(&self, path: &str, body: Value, timeout: u32) -> anyhow::Result<Vec<u8>> {
        let (code, raw) = self.post(path, body, timeout)?;
        if !(200..300).contains(&code) {
            anyhow::bail!(
                "the edge answered {code} to {path}: {}",
                String::from_utf8_lossy(&raw)
                    .chars()
                    .take(300)
                    .collect::<String>()
            );
        }
        Ok(raw)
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
        let (code, raw) = self.post("/ci/cancel", json!({ "id": id }), 30)?;
        // Gone already is cancelled enough.
        if (200..300).contains(&code) || code == 404 {
            Ok(())
        } else {
            anyhow::bail!(
                "the edge answered {code}: {}",
                String::from_utf8_lossy(&raw)
            )
        }
    }

    fn claim(&self, foreign: bool, wait_secs: u32) -> anyhow::Result<Option<Claimed>> {
        let wait = Request::claim_wait(wait_secs);
        let (code, raw) = self.post(
            "/ci/claim",
            json!({ "foreign": foreign, "wait": wait }),
            wait + 60,
        )?;
        match code {
            204 => Ok(None),
            200 => Ok(Some(serde_json::from_slice(&raw)?)),
            _ => anyhow::bail!(
                "the edge answered {code} to a claim: {}",
                String::from_utf8_lossy(&raw)
                    .chars()
                    .take(300)
                    .collect::<String>()
            ),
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

// ── LosOS Repos, over its internal socket ────────────────────────────────────

/// One HTTP/1.0 exchange over a Unix socket: the answer's status and body.
pub(crate) fn unix_http(
    socket: &Path,
    method: &str,
    path: &str,
    content_type: Option<&str>,
    body: &[u8],
    max: u64,
    timeout: Duration,
) -> anyhow::Result<(u16, Vec<u8>)> {
    let headers: Vec<(&str, &str)> = content_type.map_or_default(|ct| vec![("Content-Type", ct)]);
    unix_http_with(socket, method, path, &headers, body, max, timeout)
}

/// [`unix_http`] with headers of the caller's. Names and values must hold
/// no line break; the callers pass fixed names and checked values.
pub(crate) fn unix_http_with(
    socket: &Path,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
    max: u64,
    timeout: Duration,
) -> anyhow::Result<(u16, Vec<u8>)> {
    let head = Head::text(method, path, headers, body.len()).map_err(anyhow::Error::msg)?;
    let mut stream = std::os::unix::net::UnixStream::connect(socket)
        .with_context(|| format!("connecting to {}", socket.display()))?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    let mut raw = Vec::new();
    (&mut stream).take(max + 64 * 1024).read_to_end(&mut raw)?;
    let end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .context("no end of headers")?;
    let status_line = std::str::from_utf8(&raw[..end])?
        .lines()
        .next()
        .unwrap_or_default()
        .to_string();
    let code = status_line
        .split_whitespace()
        .nth(1)
        .context("no status")?
        .parse()?;
    let body = raw.split_off(end + 4);
    if body.len() as u64 > max {
        return Err(std::io::Error::from(std::io::ErrorKind::FileTooLarge).into());
    }
    Ok((code, body))
}
