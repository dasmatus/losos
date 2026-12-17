//! A plugin's manifest: `<name>.json` beside `<name>.wasm`.
//!
//! The manifest is the plugin's whole grant. It names the routes the plugin
//! answers and every resource its imports may touch: file roots, programs,
//! unit names, HTTP endpoints, locks. The host refuses anything else
//! whatever the plugin asks (`super::host`). It sits in the same read-only
//! directory as the component, so it is as trusted as the code it grants:
//! both come out of the same Nix build.
//!
//! Paths and endpoints may name lososd's environment as `${VAR}` or
//! `${VAR:-default}`, which is how a test, or a box with the feature off,
//! moves or drops them. An entry that expands to nothing is dropped; a
//! `${VAR}` with no default whose variable is unset refuses the plugin.

use anyhow::{bail, Context};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Body size a route accepts when its manifest entry does not say.
pub const DEFAULT_MAX_BODY: usize = 256 * 1024;
/// What the global actix limit lets through; no route may ask for more.
pub const MAX_BODY_CEILING: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Raw {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    routes: Vec<RawRoute>,
    #[serde(default)]
    files: Vec<RawFileRoot>,
    #[serde(default)]
    exec: Vec<RawExec>,
    #[serde(default)]
    units: Option<RawUnits>,
    #[serde(default)]
    http: Vec<String>,
    #[serde(default)]
    locks: Vec<String>,
    #[serde(default)]
    timers: Vec<Timer>,
    #[serde(default)]
    dispatch: bool,
    #[serde(default)]
    limits: Limits,
    #[serde(default)]
    config: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawRoute {
    method: String,
    path: String,
    #[serde(default)]
    max_body: Option<usize>,
    #[serde(default)]
    unguarded: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawFileRoot {
    path: String,
    access: Access,
    #[serde(default)]
    chown: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum RawExec {
    Name(String),
    Rule {
        program: String,
        #[serde(default)]
        uids: Vec<u32>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawUnits {
    prefix: String,
    programs: Vec<String>,
}

/// Read only, or read and write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Access {
    Ro,
    Rw,
}

/// One route the plugin answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// Upper case.
    pub method: String,
    /// `/api/look/widgets/{id}`: literal segments and `{name}` ones.
    pub path: String,
    pub max_body: usize,
    /// lososd does not authenticate the call; nginx in front still does.
    /// For the one thing a browser cannot send a token with, a CSS
    /// background picture.
    pub unguarded: bool,
}

/// A file or directory the plugin may reach, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRoot {
    pub path: String,
    pub access: Access,
    /// Uids a written file may be handed to.
    pub chown: Vec<u32>,
}

/// A program the plugin may run, and as whom besides root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecRule {
    /// A bare name looked up on lososd's PATH, or an absolute path.
    pub program: String,
    pub uids: Vec<u32>,
}

/// The transient units the plugin may start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Units {
    /// Every unit name starts with this. Always `losos-…-`.
    pub prefix: String,
    pub programs: Vec<String>,
}

/// A timer: `background.tick(name)` every `every` seconds, or once at the
/// start when `every` is absent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Timer {
    pub name: String,
    #[serde(default)]
    pub every: Option<u64>,
}

/// What one call of the plugin may spend.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Limits {
    /// Linear memory, MiB.
    #[serde(default = "default_memory")]
    #[serde(rename = "memoryMiB")]
    pub memory_mib: u32,
    /// Wall clock for a request or a tick, seconds.
    #[serde(default = "default_timeout")]
    pub timeout_secs: u32,
    /// Wall clock for a job, seconds.
    #[serde(default = "default_job_secs")]
    pub job_secs: u32,
    /// Jobs of this plugin running at once.
    #[serde(default = "default_jobs")]
    pub jobs: u32,
}

fn default_memory() -> u32 {
    64
}
fn default_timeout() -> u32 {
    30
}
fn default_job_secs() -> u32 {
    600
}
fn default_jobs() -> u32 {
    2
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            memory_mib: default_memory(),
            timeout_secs: default_timeout(),
            job_secs: default_job_secs(),
            jobs: default_jobs(),
        }
    }
}

/// A manifest with its `${VAR}`s filled in and its rules checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub description: String,
    pub routes: Vec<Route>,
    pub files: Vec<FileRoot>,
    pub exec: Vec<ExecRule>,
    pub units: Option<Units>,
    pub http: Vec<String>,
    pub locks: Vec<String>,
    pub timers: Vec<Timer>,
    pub dispatch: bool,
    pub limits: Limits,
    pub config: BTreeMap<String, String>,
}

/// A plugin name, a lock name: lower-case letters, digits and `-`.
pub(crate) fn is_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 48
        && s.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// An absolute path with no `.`, `..`, empty segment or trailing `/`.
pub(crate) fn is_clean_path(p: &str) -> bool {
    p.starts_with('/')
        && p.len() > 1
        && !p.ends_with('/')
        && !p.contains('\0')
        && p[1..]
            .split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// Where `${VAR}` in a manifest is looked up: the daemon's environment,
/// or a map in tests.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Fill in `${VAR}` and `${VAR:-default}` from `env`.
pub(crate) fn expand(s: &str, env: Env<'_>) -> anyhow::Result<String> {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let end = after
            .find('}')
            .with_context(|| format!("unclosed ${{ in {s:?}"))?;
        let inner = &after[..end];
        let (var, default) = match inner.split_once(":-") {
            Some((v, d)) => (v, Some(d)),
            None => (inner, None),
        };
        if var.is_empty()
            || !var
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        {
            bail!("{var:?} in {s:?} is not an environment variable name");
        }
        match (env(var).filter(|v| !v.is_empty()), default) {
            (Some(v), _) => out.push_str(&v),
            (None, Some(d)) => out.push_str(d),
            (None, None) => bail!("{s:?} needs ${var}, which lososd's environment does not set"),
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

impl Manifest {
    /// Parse `json`, expand it against `env` and check every rule. `stem`
    /// is the file name the manifest was found under, which must be its
    /// `name`.
    pub(crate) fn parse(json: &[u8], stem: &str, env: Env<'_>) -> anyhow::Result<Manifest> {
        let raw: Raw = serde_json::from_slice(json).context("the manifest is not valid")?;
        if !is_name(&raw.name) {
            bail!("{:?} is not a plugin name", raw.name);
        }
        if raw.name != stem {
            bail!(
                "the manifest names {:?} but sits beside {stem}.wasm",
                raw.name
            );
        }

        let mut routes: Vec<Route> = Vec::new();
        for r in raw.routes {
            let route = r.checked()?;
            if routes
                .iter()
                .any(|x| x.method == route.method && x.path == route.path)
            {
                bail!("route {} {} is listed twice", route.method, route.path);
            }
            routes.push(route);
        }

        let mut files = Vec::new();
        for f in raw.files {
            files.extend(f.checked(env)?);
        }

        let mut exec = Vec::new();
        for e in raw.exec {
            exec.extend(e.checked(env)?);
        }

        let units = raw.units.map(|u| u.checked(env)).transpose()?;

        let mut http = Vec::new();
        for h in raw.http {
            let h = expand(&h, env)?;
            if h.is_empty() {
                continue;
            }
            check_endpoint(&h)?;
            http.push(h);
        }

        for l in &raw.locks {
            if !is_name(l) {
                bail!("{l:?} is not a lock name");
            }
        }
        for t in &raw.timers {
            if !is_name(&t.name) {
                bail!("{:?} is not a timer name", t.name);
            }
            if t.every == Some(0) {
                bail!("timer {}: every must be at least 1 second", t.name);
            }
        }
        if raw.limits.memory_mib == 0 || raw.limits.memory_mib > 1024 {
            bail!("limits.memoryMiB must be 1 to 1024");
        }
        if raw.limits.timeout_secs == 0 || raw.limits.job_secs == 0 || raw.limits.jobs == 0 {
            bail!("limits must be at least 1");
        }

        let mut config = BTreeMap::new();
        for (k, v) in raw.config {
            config.insert(k, expand(&v, env)?);
        }

        Ok(Manifest {
            name: raw.name,
            description: raw.description,
            routes,
            files,
            exec,
            units,
            http,
            locks: raw.locks,
            timers: raw.timers,
            dispatch: raw.dispatch,
            limits: raw.limits,
            config,
        })
    }
}

/// `/api/a/{b}/c`: literal segments of URL-safe characters and whole-segment
/// `{name}`s.
/// A pattern may end in one `/`, the index of a prefix (`/api/basic/`); no
/// other segment may be empty.
fn is_route_pattern(p: &str) -> bool {
    let p = p.strip_suffix('/').unwrap_or(p);
    p[1..].split('/').all(|seg| {
        if let Some(name) = seg.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
        } else {
            !seg.is_empty()
                && seg != "."
                && seg != ".."
                && seg
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        }
    })
}

/// A program is a bare name, or a clean absolute path. Never a shell or a
/// way back to arbitrary commands: those would turn one grant into root.
fn check_program(p: &str) -> anyhow::Result<()> {
    const NEVER: &[&str] = &[
        "sh",
        "bash",
        "dash",
        "zsh",
        "env",
        "sudo",
        "su",
        "runuser",
        "setpriv",
        "nsenter",
        "systemd-run",
        "machinectl",
        "busybox",
        "xargs",
        "find",
        "perl",
        "python3",
        "python",
    ];
    let base = p.rsplit('/').next().unwrap_or(p);
    if NEVER.contains(&base) {
        bail!("{p:?} would run anything; it cannot be granted");
    }
    let ok = if p.contains('/') {
        is_clean_path(p)
    } else {
        !p.is_empty()
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b))
    };
    if !ok {
        bail!("{p:?} is not a program name or a clean absolute path");
    }
    Ok(())
}

/// `http://host[:port]`, `https://host[:port]`, `https://*` or
/// `unix:/path.sock`.
fn check_endpoint(e: &str) -> anyhow::Result<()> {
    if let Some(sock) = e.strip_prefix("unix:") {
        if !is_clean_path(sock) {
            bail!("{e:?}: the socket must be a clean absolute path");
        }
        return Ok(());
    }
    if e == "https://*" {
        return Ok(());
    }
    let rest = e
        .strip_prefix("http://")
        .or_else(|| e.strip_prefix("https://"))
        .with_context(|| format!("{e:?} is not an http(s) origin or unix: socket"))?;
    if rest.is_empty()
        || rest.contains('/')
        || rest.contains('@')
        || !rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-.:[]".contains(&b))
    {
        bail!("{e:?} must be an origin: scheme, host and port, nothing more");
    }
    Ok(())
}

mod check;
#[cfg(test)]
mod tests;
