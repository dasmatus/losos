//! Running an app as a Docker Swarm stack on the box's rootless Docker
//! (`modules/apps/`), as one of the box's three accounts.
//!
//! [`shape_compose`] takes a Compose file in the LosOS app format
//! (`handbook/docs/in-depth/app-format.md`): what the AI builder writes,
//! what the box's own apps ship as, what an owner pastes. The project it
//! makes keeps the rules: every service on the host network under the
//! account's uid, no capabilities, its data in
//! `/home/<account>/data/apps/<name>`, a port from 1024 up that the box does
//! not keep for itself. Anything that would reach past them (a folder of the
//! box, a device, privileges, a build) refuses with a sentence.
//!
//! Services reach each other at `127.0.0.1`, and by name: every service name
//! is an `extra_hosts` entry for `127.0.0.1`.
//!
//! [`Stack`] turns the project into the file `docker stack deploy` takes,
//! with its secrets and configs, its health checks and its update rules, and
//! [`OnDisk`] writes it. Traefik's route to the app's page is a file the
//! install job writes, so no label of an app routes anything.
//! No socket of a container engine anywhere in the file ([`SocketScan`]).

use crate::apps::{check_port, refuse, Refusal, RunAs, ShapeCtx};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

mod access_list;
mod env_file;
mod labels;
mod on_disk;
mod service_text;
mod shape;
mod socket_scan;
mod stack;
mod tree;
pub use access_list::AccessList;
pub use env_file::EnvFile;
pub use on_disk::OnDisk;
pub use service_text::ServiceText;
pub use socket_scan::SocketScan;
pub use stack::{Shipped, Stack};
pub use tree::Tree;

/// Where every app's stack lives: the files it mounts, under its account,
/// and root's copy of what it is deployed from, under `held`.
pub const STACKS_ROOT: &str = "/var/lib/losos-stacks";

/// The most services one app may have.
pub const MAX_SERVICES: usize = 32;

/// The folder of the files an app mounts, one folder inside per version.
#[must_use]
pub fn project_dir(run_as: RunAs, release: &str) -> String {
    format!("{STACKS_ROOT}/{}/{release}", run_as.as_str())
}

/// Root's folder for the stack an app is about to become: the stack file,
/// its secrets and configs, and the images it needs. The deploy script
/// (`modules/stacks.nix`) keeps the last one that worked beside it.
#[must_use]
pub fn held_dir(release: &str) -> String {
    format!("{STACKS_ROOT}/held/{}/next", stack_name(release))
}

/// The stack's name, which prefixes every service's name in the Swarm.
#[must_use]
pub fn stack_name(release: &str) -> String {
    format!("app-{release}")
}

/// An app checked and hardened, before it is made a [`Stack`].
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    /// The services, and the files its secrets and configs come from.
    pub compose: Value,
    /// Folders in the user's data domain to make.
    pub dirs: Vec<String>,
    /// Shipped files and folders a service mounts, relative to the app.
    pub mounted: BTreeSet<String>,
    /// Services that hold a port, so an update stops the old one first.
    pub listeners: BTreeSet<String>,
    /// Every TCP port a service listens on.
    pub ports: Vec<u16>,
    /// The one the page links to.
    pub primary: Option<u16>,
    /// Image archives in the Nix store, loaded before the stack starts.
    pub images: Vec<String>,
}

// ── Small parts ───────────────────────────────────────────────────────────

fn is_service_name(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 63
        && n.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

/// A named volume becomes a folder, so its name must be one.
fn is_volume_name(n: &str) -> bool {
    is_service_name(n) && !n.contains("..")
}

/// A path the app shipped, relative to its project, without `..`. Returns
/// it without the leading `./`.
fn relative(path: &str) -> Option<String> {
    let p = path.trim();
    let p = p.strip_prefix("./").unwrap_or(p);
    let p = p.trim_end_matches('/');
    if p.is_empty() || p == "." {
        return Some(String::new());
    }
    if p.starts_with('/') || p.starts_with('~') || p.contains('\0') {
        return None;
    }
    let ok = p
        .split('/')
        .all(|part| !part.is_empty() && part != "." && part != "..");
    ok.then(|| p.to_string())
}

/// `path` is something the app shipped: a file, or a folder above one.
fn shipped(path: &str, files: &[String]) -> bool {
    path.is_empty()
        || files
            .iter()
            .any(|f| f == path || f.starts_with(&format!("{path}/")))
}

fn as_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn port_of(v: &Value) -> Option<u16> {
    match v {
        Value::Number(n) => n.as_u64().and_then(|n| u16::try_from(n).ok()),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// The container port of a Compose `ports` entry: `8080`, `"80:8080"`,
/// `"127.0.0.1:80:8080/tcp"`, `{target: 8080}`. `None` for UDP and ranges.
fn compose_port(entry: &Value) -> Option<u16> {
    match entry {
        Value::Object(m) => {
            if m.get("protocol")
                .and_then(Value::as_str)
                .is_some_and(|p| p != "tcp")
            {
                return None;
            }
            m.get("target").and_then(port_of)
        }
        Value::Number(_) => port_of(entry),
        Value::String(s) => {
            let (spec, proto) = s.split_once('/').unwrap_or((s, "tcp"));
            if proto != "tcp" {
                return None;
            }
            spec.rsplit(':').next()?.trim().parse().ok()
        }
        _ => None,
    }
}

/// The settings every service gets, whatever it asked for.
fn harden(service: &mut Map<String, Value>, uid: u32, hosts: &[String]) {
    service.insert("user".into(), json!(format!("{uid}:{uid}")));
    service.insert("cap_drop".into(), json!(["ALL"]));
    let entries: Vec<String> = hosts.iter().map(|h| format!("{h}:127.0.0.1")).collect();
    service.insert("extra_hosts".into(), json!(entries));
}

/// Every port the app listens on, checked, and the one with its page.
fn finish(
    ports: &[(u16, String)],
    wanted: Option<u16>,
    ctx: &ShapeCtx,
) -> Result<(Vec<u16>, Option<u16>), Refusal> {
    let mut all: Vec<u16> = ports.iter().map(|(p, _)| *p).collect();
    all.extend(wanted);
    all.sort_unstable();
    all.dedup();
    for port in &all {
        check_port(*port, ctx)?;
    }
    let named_web = |n: &str| ["http", "web", "ui", "https"].iter().any(|w| n.contains(w));
    let primary = wanted.or_else(|| {
        ports
            .iter()
            .find(|(_, n)| named_web(n))
            .or_else(|| ports.first())
            .map(|(p, _)| *p)
    });
    Ok((all, primary))
}

// ── A Compose file ────────────────────────────────────────────────────────

/// Service keys passed through as they are.
const KEPT: &[&str] = &[
    "image",
    "command",
    "entrypoint",
    "working_dir",
    "read_only",
    "depends_on",
    "stop_signal",
    "stop_grace_period",
    "init",
    "platform",
    "shm_size",
    "stdin_open",
    "tty",
];

/// Service keys dropped without a word: they mean nothing on the host
/// network of one box, or the box sets them itself.
const DROPPED: &[&str] = &[
    "container_name",
    "hostname",
    "domainname",
    "networks",
    "deploy",
    "logging",
    "mem_limit",
    "memswap_limit",
    "mem_reservation",
    "cpus",
    "cpu_shares",
    "cpu_quota",
    "cpuset",
    "ulimits",
    "user",
    "scale",
    "profiles",
    "dns",
    "dns_search",
    "mac_address",
    "pull_policy",
];

/// Shape a Compose file to run on this box as `ctx.run_as`. `shipped` is
/// every file the app came with, relative to its folder.
/// # Errors
/// When the file does not parse or asks for something refused here.
pub fn shape_compose(
    doc: Value,
    ctx: &ShapeCtx,
    shipped_files: &[String],
) -> Result<Project, Refusal> {
    SocketScan(&doc).check()?;
    shape::Shaper::shape(doc, ctx, shipped_files)
}

fn environment(service: &str, value: Value) -> Result<Value, Refusal> {
    let mut env = Map::new();
    match value {
        Value::Object(m) => {
            for (k, v) in m {
                if v.is_null() {
                    continue;
                }
                let Some(v) = as_string(&v) else {
                    return refuse(format!(
                        "The service {service} sets {k} to something that is not text."
                    ));
                };
                env.insert(k, json!(v));
            }
        }
        Value::Array(list) => {
            for entry in list {
                let Some(line) = entry.as_str() else {
                    return refuse(format!(
                        "The service {service} lists its environment strangely."
                    ));
                };
                // `KEY` alone takes the value from the shell that starts
                // the app, and that shell has nothing for it.
                if let Some((k, v)) = line.split_once('=') {
                    env.insert(k.to_string(), json!(v));
                }
            }
        }
        _ => {
            return refuse(format!(
                "The service {service} lists its environment strangely."
            ))
        }
    }
    Ok(Value::Object(env))
}

/// One `volumes` entry of a service, as a long-form mount the box allows.
fn compose_mount(
    service: &str,
    entry: &Value,
    named: &BTreeSet<String>,
    root: &str,
    shipped_files: &[String],
    dirs: &mut Vec<String>,
) -> Result<Value, Refusal> {
    let (kind, source, target, read_only) = match entry {
        Value::String(s) => {
            let parts: Vec<&str> = s.split(':').collect();
            match parts.as_slice() {
                [target] => (
                    "volume".to_string(),
                    String::new(),
                    (*target).to_string(),
                    false,
                ),
                [source, target] => (
                    String::new(),
                    (*source).to_string(),
                    (*target).to_string(),
                    false,
                ),
                [source, target, mode] => (
                    String::new(),
                    (*source).to_string(),
                    (*target).to_string(),
                    mode.split(',').any(|m| m == "ro"),
                ),
                _ => return refuse(format!("The service {service} has a strange volume ({s}).")),
            }
        }
        Value::Object(m) => (
            m.get("type")
                .and_then(Value::as_str)
                .unwrap_or("volume")
                .to_string(),
            m.get("source")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            m.get("target")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            m.get("read_only").and_then(Value::as_bool).unwrap_or(false),
        ),
        _ => {
            return refuse(format!(
                "The service {service} lists its volumes strangely."
            ))
        }
    };
    if !target.starts_with('/') {
        return refuse(format!(
            "The service {service} mounts a volume at a strange place ({target})."
        ));
    }
    if kind == "tmpfs" {
        return Ok(json!({ "type": "tmpfs", "target": target }));
    }
    // An anonymous volume lives in the account's image store and goes with
    // the container.
    if source.is_empty() {
        if kind == "bind" {
            return refuse(format!("The service {service} binds nothing at {target}."));
        }
        return Ok(json!({ "type": "volume", "target": target }));
    }
    let is_path = source.starts_with('.') || source.starts_with('/') || source.starts_with('~');
    if kind == "bind" || (kind.is_empty() && is_path) {
        let Some(rel) = relative(&source) else {
            return refuse(format!(
                "The service {service} asks for the box's own folder {source}, which apps on \
                 this box cannot have. Use a named volume for its data."
            ));
        };
        if !shipped(&rel, shipped_files) {
            return refuse(format!(
                "The service {service} mounts {source}, which the app does not ship."
            ));
        }
        // Where the files are on the box is the stack's to say. They are
        // one version of the app, so nothing may write to them.
        return Ok(json!({
            "type": "shipped", "source": rel, "target": target, "read_only": true,
        }));
    }
    if kind == "volume" || kind.is_empty() {
        if !named.contains(&source) {
            return refuse(format!(
                "The service {service} mounts the volume {source}, which the compose file does not define."
            ));
        }
        let path = format!("{root}/{source}");
        dirs.push(path.clone());
        return Ok(
            json!({ "type": "bind", "source": path, "target": target, "read_only": read_only }),
        );
    }
    refuse(format!(
        "The service {service} asks for a {kind} volume, which apps on this box cannot have."
    ))
}

#[cfg(test)]
mod tests;
