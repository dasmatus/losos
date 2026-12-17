//! The runner: `losos-ci runner`, as the `shared` user. It asks the
//! daemon for work over the runner socket, unpacks the commit into a job
//! directory, runs the steps ([`job`]) in the job's containers, which pm
//! starts and stops with Mesh CI's pm plugin ([`pm`]), and reports the log
//! and the result as it goes.

pub mod artifacts;
pub mod beneath;
pub mod commands;
pub mod job;
pub mod pm;
mod progress;
pub mod sandbox;

use super::net::{unix_http, Report};
use anyhow::Context;
use sandbox::{Dirs, Host, Limits, Sandbox};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How the runner is set up (`modules/ci.nix`).
#[derive(Debug, Clone)]
pub struct Config {
    pub socket: PathBuf,
    /// Job directories go here, one per job, removed after it.
    pub work: PathBuf,
    /// This box, `runner.name`.
    pub name: String,
    /// `pm`, or `host` to run steps as plain processes.
    pub sandbox: String,
    /// The image a job runs in when its `runs-on` names no other. The pm
    /// plugin loads it from the store before a job that needs it.
    pub default_image: String,
    /// pm and its configuration with Mesh CI's plugin: the job's containers
    /// and `uses: losos-project/pm`.
    pub pm: Option<pm::Tool>,
    /// `runs-on` label to image.
    pub images: BTreeMap<String, String>,
    pub limits: Limits,
    pub node: Option<String>,
}

/// The most of a log one report carries; the edge takes 512 KiB.
const MAX_CHUNK: usize = 256 * 1024;

fn post(socket: &Path, path: &str, body: &Value, wait: Duration) -> anyhow::Result<(u16, Vec<u8>)> {
    unix_http(
        socket,
        "POST",
        path,
        Some("application/json"),
        &serde_json::to_vec(body)?,
        40 * 1024 * 1024,
        wait,
    )
}

/// A job as the daemon hands it over.
struct Work {
    kind: String,
    id: String,
    origin: String,
    name: String,
    payload: Value,
    timeout: Duration,
    archive: Vec<u8>,
}

fn claim(socket: &Path) -> anyhow::Result<Option<Work>> {
    use base64::Engine as _;
    let (code, body) = post(
        socket,
        "/runner/claim",
        &json!({ "wait": 20 }),
        Duration::from_secs(90),
    )?;
    match code {
        204 => Ok(None),
        200 => {
            let v: Value = serde_json::from_slice(&body)?;
            let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
            Ok(Some(Work {
                kind: s("kind"),
                id: s("id"),
                origin: s("origin"),
                name: s("name"),
                payload: v["payload"].clone(),
                timeout: Duration::from_secs(v["timeoutSecs"].as_u64().unwrap_or(3600).max(60)),
                archive: base64::engine::general_purpose::STANDARD
                    .decode(s("archive").as_bytes())
                    .context("the archive is not base64")?,
            }))
        }
        _ => anyhow::bail!(
            "the daemon answered {code}: {}",
            String::from_utf8_lossy(&body)
        ),
    }
}

fn report(socket: &Path, kind: &str, id: &str, r: &Report) -> anyhow::Result<bool> {
    let mut body = serde_json::to_value(r)?;
    body["kind"] = json!(kind);
    body["id"] = json!(id);
    let (code, raw) = post(socket, "/runner/report", &body, Duration::from_secs(60))?;
    if code != 200 {
        anyhow::bail!(
            "the daemon answered {code}: {}",
            String::from_utf8_lossy(&raw)
        );
    }
    let v: Value = serde_json::from_slice(&raw)?;
    Ok(v["stop"].as_bool().unwrap_or(false))
}

/// Hand the daemon an artifact of the job, which it keeps with the run.
fn keep(socket: &Path, kind: &str, id: &str, name: &str, data: &[u8]) -> anyhow::Result<()> {
    use base64::Engine as _;
    let data = base64::engine::general_purpose::STANDARD.encode(data);
    let body = json!({ "kind": kind, "id": id, "name": name, "data": data });
    let (code, raw) = post(socket, "/runner/artifact", &body, Duration::from_secs(300))?;
    if !(200..300).contains(&code) {
        let v: Value = serde_json::from_slice(&raw).unwrap_or_default();
        let why = v["error"].as_str().map_or_else(
            || String::from_utf8_lossy(&raw).into_owned(),
            str::to_string,
        );
        anyhow::bail!("{why}");
    }
    Ok(())
}

/// An action from GitHub: the tarball of `repo` at `git_ref`, by curl.
fn fetch_action(repo: &str, git_ref: &str) -> anyhow::Result<Vec<u8>> {
    let url = format!("https://codeload.github.com/{repo}/tar.gz/{git_ref}");
    let out = std::process::Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--location"])
        .args(["--proto", "=https", "--max-time", "300"])
        .args(["--max-filesize", &(200 * 1024 * 1024).to_string()])
        .arg(&url)
        .stdin(std::process::Stdio::null())
        .output()
        .context("running curl")?;
    if !out.status.success() {
        anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(out.stdout)
}

/// The image for a job: its `container:`, else the first `runs-on` label
/// the box has an image for, else the default.
fn image_for(cfg: &Config, payload: &Value) -> String {
    let container = &payload["container"];
    let from_container = match container {
        Value::String(s) => Some(s.clone()),
        Value::Object(m) => m.get("image").and_then(Value::as_str).map(str::to_string),
        _ => None,
    };
    if let Some(img) = from_container.filter(|s| !s.is_empty()) {
        return img;
    }
    payload["runsOn"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .find_map(|l| cfg.images.get(&l.to_ascii_lowercase()).cloned())
        .unwrap_or_else(|| cfg.default_image.clone())
}

/// One job, start to end. The log goes to the daemon every two seconds.
fn run_one(cfg: &Config, work: &Work) {
    let buf = Arc::new(Mutex::new(String::new()));
    let stop = Arc::new(AtomicBool::new(false));
    let done = Arc::new(AtomicBool::new(false));
    let flusher = work.flusher(&cfg.socket, &buf, &stop, &done);
    let say = |line: &str| {
        let mut b = buf
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        b.push_str(line);
        b.push('\n');
    };
    say(&format!(
        "Running {} from {} on {}.",
        work.name, work.origin, cfg.name
    ));

    let root = cfg.work.join(format!(
        "{}-{}",
        work.kind,
        work.id.replace(['/', '.'], "_")
    ));
    let _ = std::fs::remove_dir_all(&root);
    let outcome = (|| -> anyhow::Result<job::Outcome> {
        let dirs = Dirs::new(&root)?;
        dirs.beneath()
            .unpack(&work.archive, &dirs.workspace, false)
            .context("unpacking the commit")?;
        let bundled = dirs.workspace.join(crate::ci::artifacts::Bundle::dir());
        if bundled.is_dir() {
            std::fs::remove_dir_all(&dirs.artifacts)?;
            std::fs::rename(&bundled, &dirs.artifacts)?;
        }
        let mut sandbox: Box<dyn Sandbox> = if cfg.sandbox == "host" {
            Box::new(Host::new(&dirs))
        } else {
            let image = image_for(cfg, &work.payload);
            say(&format!("##[group]Starting the job's container ({image})"));
            let mut log = |l: &str| say(l);
            let tool = cfg
                .pm
                .clone()
                .context("this runner has no pm to start containers with")?;
            let id = format!("{}-{}", work.kind, work.id);
            let spec = pm::Spec {
                id: &id,
                image: &image,
                container: &work.payload["container"],
                services: &work.payload["services"],
            };
            let p = pm::Pm::start(
                tool,
                &dirs,
                &spec,
                cfg.limits.clone(),
                cfg.node.clone(),
                &mut log,
            );
            say("##[endgroup]");
            Box::new(p?)
        };
        let deadline = Instant::now() + work.timeout;
        let stop_now = || stop.load(Ordering::Relaxed) || Instant::now() >= deadline;
        let mut log = |l: &str| say(l);
        let keep = |name: &str, data: &[u8]| keep(&cfg.socket, &work.kind, &work.id, name, data);
        let mut j = job::Job {
            payload: &work.payload,
            dirs: &dirs,
            runner_name: &cfg.name,
            sandbox: sandbox.as_mut(),
            fetch: &fetch_action,
            pm: cfg.pm.as_ref(),
            keep: &keep,
            stop: &stop_now,
            log: &mut log,
        };
        let mut out = job::run(&mut j);
        sandbox.finish();
        if Instant::now() >= deadline && !stop.load(Ordering::Relaxed) {
            say("##[error]The job ran past its timeout-minutes.");
            out.state = "failure";
        }
        Ok(out)
    })();
    let _ = std::fs::remove_dir_all(&root);
    let (state, outputs) = match outcome {
        Ok(o) => (o.state, o.outputs),
        Err(e) => {
            say(&format!("##[error]{e:#}"));
            ("error", Map::new())
        }
    };
    say(&format!("The job ended: {state}."));
    done.store(true, Ordering::Relaxed);
    let _ = flusher.join();
    work.report_end(&cfg.socket, &buf, state, &outputs);
}

/// Up to [`MAX_CHUNK`] bytes off the front of the buffer, on a character
/// boundary.
fn take_chunk(buf: &Mutex<String>) -> String {
    let mut b = buf
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if b.len() <= MAX_CHUNK {
        return std::mem::take(&mut *b);
    }
    let mut cut = MAX_CHUNK;
    while !b.is_char_boundary(cut) {
        cut -= 1;
    }
    let rest = b.split_off(cut);
    std::mem::replace(&mut *b, rest)
}

/// Take jobs one at a time, forever.
/// # Errors
/// When the runner cannot reach the edge at all.
pub fn run(cfg: &Config) -> anyhow::Result<()> {
    std::fs::create_dir_all(&cfg.work)?;
    if let (Some(pm), true) = (&cfg.pm, cfg.sandbox != "host") {
        pm.sweep();
    }
    loop {
        match claim(&cfg.socket) {
            Ok(Some(work)) => run_one(cfg, &work),
            Ok(None) => {}
            Err(e) => {
                tracing::warn!("asking for work: {e:#}");
                std::thread::sleep(Duration::from_secs(5));
            }
        }
    }
}

#[cfg(test)]
mod tests;
