//! Running an app as `notshared` on Podman: a Compose project per app,
//! rootless, one quadlet per service (`modules/apps/`).
//!
//! [`shape_compose`] takes a Compose file in the LosOS app format
//! (`handbook/docs/in-depth/app-format.md`): what the AI builder writes,
//! what the box's own apps ship as, what an owner pastes. The project it
//! makes keeps the rules: every service on the host network as `notshared`
//! (uid 1000 inside the container too, through `userns_mode: keep-id`), no
//! capabilities and no way to gain any, its data in
//! `/home/notshared/data/apps/<name>`, a port from 1024 up that the box does
//! not keep for itself. Anything that would reach past them (a folder of the
//! box, a device, privileges, a build) refuses with a sentence.
//!
//! Services reach each other at `127.0.0.1`, and by name: every service name
//! (and, for a chart, every Service name in the chart) is an `extra_hosts`
//! entry for `127.0.0.1`. The ports have to match, because nothing sits in
//! between: a chart Service on port 80 in front of a container on 8080 is
//! reached at 8080.
//!
//! # How the LAN reaches it
//!
//! Traefik on the box (`modules/apps/`) holds the forward range and reads
//! its routes off the containers: every service of an app carries the labels
//! [`route`] writes, which send the app's LAN port (`frontPort`) to its
//! primary port on `127.0.0.1`, through the `lan-only` middleware. Labels an
//! app brings under `traefik.` or `losos.` are dropped first, so an app
//! cannot route itself onto another app's port, or past the LAN guard. The
//! box's own apps get no route: nginx serves them on a path of the front
//! door.
//! No socket of a container engine anywhere in the file ([`SocketScan`]).
//! Pure: JSON in, a [`Project`] out; `losos-app-shape` writes it to disk.

use crate::apps::{check_port, refuse, Refusal, RunAs, ShapeCtx};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

mod on_disk;
mod socket_scan;
mod tree;
mod unit_text;
pub use on_disk::OnDisk;
pub use socket_scan::SocketScan;
pub use tree::Tree;
pub use unit_text::UnitText;

/// Where every user's Podman state lives: its image store and one directory
/// per app. Under `/var`, so it is persisted, and outside the home, which is
/// tmpfs above `data/`.
pub const PODMAN_ROOT: &str = "/var/lib/losos-podman";

/// What the box writes into an app's project directory.
pub const COMPOSE_FILE: &str = "compose.json";

/// Image archives to load before the project starts, one path per line.
pub const IMAGES_FILE: &str = "images.txt";

/// The files an app ships, and the ones made from a chart's config maps and
/// secrets, under the project directory.
pub const FILES_DIR: &str = "files";

/// The most services one app may have.
pub const MAX_SERVICES: usize = 32;

/// The app's directory under [`PODMAN_ROOT`].
#[must_use]
pub fn project_dir(run_as: RunAs, release: &str) -> String {
    format!("{PODMAN_ROOT}/{}/projects/{release}", run_as.as_str())
}

/// Root's own copy of what the generated units are made from: the shaped
/// `compose.json` and `images.txt`. The project directory belongs to the
/// app's user, so root never reads a unit's text from there.
#[must_use]
pub fn held_dir(release: &str) -> String {
    format!("{PODMAN_ROOT}/held/{release}")
}

/// The Compose project name, which prefixes every container's name.
#[must_use]
pub fn project_name(release: &str) -> String {
    format!("losos-{release}")
}

/// A file the box writes into `files/` before the app starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Relative to the project's `files/`.
    pub path: String,
    pub bytes: Vec<u8>,
    /// The chart asked for it to be executable (`defaultMode` or an item's
    /// `mode` with an execute bit): its owner may run it.
    pub exec: bool,
}

/// An app as Podman Compose will run it.
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    /// What goes into `compose.json`.
    pub compose: Value,
    /// Files made for it (a chart's config maps and secrets).
    pub files: Vec<File>,
    /// Folders in the user's data domain to make, owned by the user.
    pub dirs: Vec<String>,
    /// Folders inside the project to make, owned by the user (a pod's
    /// scratch space).
    pub scratch: Vec<String>,
    /// Every TCP port a service listens on.
    pub ports: Vec<u16>,
    /// The one the page links to.
    pub primary: Option<u16>,
    /// Image archives in the Nix store, loaded before the project starts.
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
    service.insert("network_mode".into(), json!("host"));
    service.insert("user".into(), json!(format!("{uid}:{uid}")));
    service.insert("userns_mode".into(), json!("keep-id"));
    service.insert("cap_drop".into(), json!(["ALL"]));
    service.insert("security_opt".into(), json!(["no-new-privileges"]));
    if !hosts.is_empty() {
        let entries: Vec<String> = hosts.iter().map(|h| format!("{h}:127.0.0.1")).collect();
        service.insert("extra_hosts".into(), json!(entries));
    }
}

/// The Traefik router and service an app's labels name: `app-<release>`,
/// so `app-notes@docker` in Traefik's API and metrics is the app `notes`.
#[must_use]
pub fn route_name(release: &str) -> String {
    format!("app-{release}")
}

/// The Traefik entrypoint that listens on a LAN port of the forward range
/// (`modules/apps/` declares one per port).
#[must_use]
pub fn entrypoint(front: u16) -> String {
    format!("port-{front}")
}

/// A service's own labels, as a map. Compose takes a map or a list of
/// `key=value`; anything else, or a value that is not text, is refused.
fn labels_of(service: &str, value: Option<Value>) -> Result<BTreeMap<String, String>, Refusal> {
    let mut out = BTreeMap::new();
    match value {
        None | Some(Value::Null) => {}
        Some(Value::Object(m)) => {
            for (k, v) in m {
                let Some(v) = as_string(&v) else {
                    return refuse(format!(
                        "The service {service} sets the label {k} to something that is not text."
                    ));
                };
                out.insert(k, v);
            }
        }
        Some(Value::Array(list)) => {
            for entry in list {
                let Some(line) = entry.as_str() else {
                    return refuse(format!("The service {service} lists its labels strangely."));
                };
                let (k, v) = line.split_once('=').unwrap_or((line, ""));
                out.insert(k.to_string(), v.to_string());
            }
        }
        Some(_) => return refuse(format!("The service {service} lists its labels strangely.")),
    }
    Ok(out)
}

/// Label every service so Traefik routes the app's LAN port to `primary`.
///
/// Every service rather than the one that listens: the services share the
/// host's network, so the route's address is `127.0.0.1:<primary>` whichever
/// container carries it, and Traefik merges the identical copies. The route
/// then lasts while any of the app's containers runs, and which one owns the
/// port (an `x-losos.port`, a chart's Service) need not be known.
fn route(
    services: &mut Map<String, Value>,
    primary: Option<u16>,
    ctx: &ShapeCtx,
) -> Result<(), Refusal> {
    let name = route_name(&ctx.release);
    for (sname, svc) in services.iter_mut() {
        let Value::Object(s) = svc else { continue };
        let mut labels = labels_of(sname, s.remove("labels"))?;
        labels.retain(|k, _| {
            let k = k.trim().to_ascii_lowercase();
            !k.starts_with("traefik.") && !k.starts_with("losos.")
        });
        labels.insert("losos.app".into(), ctx.release.clone());
        match (ctx.front_port, primary) {
            (Some(front), Some(port)) => {
                let router = format!("traefik.http.routers.{name}");
                for (k, v) in [
                    ("traefik.enable".to_string(), "true".to_string()),
                    (format!("{router}.entrypoints"), entrypoint(front)),
                    (format!("{router}.rule"), "PathPrefix(`/`)".into()),
                    (format!("{router}.middlewares"), "lan-only@file".into()),
                    (format!("{router}.service"), name.clone()),
                    (
                        format!("traefik.http.services.{name}.loadbalancer.server.port"),
                        port.to_string(),
                    ),
                ] {
                    labels.insert(k, v);
                }
            }
            _ => {
                labels.insert("traefik.enable".into(), "false".into());
            }
        }
        s.insert("labels".into(), json!(labels));
    }
    Ok(())
}

fn finish(
    mut services: Map<String, Value>,
    ports: Vec<(u16, Option<String>)>,
    wanted: Option<u16>,
    ctx: &ShapeCtx,
) -> Result<(Value, Vec<u16>, Option<u16>), Refusal> {
    let mut all: Vec<u16> = ports.iter().map(|(p, _)| *p).collect();
    if let Some(w) = wanted {
        all.push(w);
    }
    all.sort_unstable();
    all.dedup();
    for port in &all {
        check_port(*port, ctx)?;
    }
    let named_web = |n: &Option<String>| {
        n.as_deref()
            .is_some_and(|n| ["http", "web", "ui", "https"].iter().any(|w| n.contains(w)))
    };
    let primary = wanted.or_else(|| {
        ports
            .iter()
            .find(|(_, n)| named_web(n))
            .or_else(|| ports.first())
            .map(|(p, _)| *p)
    });
    route(&mut services, primary, ctx)?;
    let compose = json!({
        "name": project_name(&ctx.release),
        "services": services,
        // One pod per project is podman-compose's default, and a pod cannot
        // take `--userns=keep-id` or join the host's network.
        "x-podman": { "in_pod": false },
    });
    Ok((compose, all, primary))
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
    "healthcheck",
    "stop_signal",
    "stop_grace_period",
    "init",
    "labels",
    "pull_policy",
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
];

/// Shape a Compose file to run on this box as `ctx.run_as`. `shipped` is
/// every file the app came with, relative to its folder.
pub fn shape_compose(
    doc: Value,
    ctx: &ShapeCtx,
    shipped_files: &[String],
) -> Result<Project, Refusal> {
    SocketScan(&doc).check()?;
    let Value::Object(mut top) = doc else {
        return refuse("The app's compose file is not a map of settings.");
    };
    let uid = ctx.run_as.uid();
    let root = ctx.run_as.data_root(&ctx.release);
    let files_root = format!("{}/{FILES_DIR}", project_dir(ctx.run_as, &ctx.release));

    let meta = top.remove("x-losos").unwrap_or(Value::Null);
    let wanted = meta
        .get("port")
        .map(|p| port_of(p).ok_or_else(|| Refusal("x-losos.port must be a port number.".into())));
    let wanted = wanted.transpose()?;
    let mut images = Vec::new();
    if let Some(list) = meta.get("images") {
        let Some(list) = list.as_array() else {
            return refuse("x-losos.images must be a list of image archives.");
        };
        for archive in list {
            let Some(a) = archive.as_str() else {
                return refuse("x-losos.images must be a list of image archives.");
            };
            if !a.starts_with("/nix/store/") || a.contains("..") || a.contains('\n') {
                return refuse(format!(
                    "The image archive {a} is not in the Nix store, which is the only place \
                     this box loads one from."
                ));
            }
            images.push(a.to_string());
        }
    }

    for key in top.keys() {
        match key.as_str() {
            "services" | "volumes" | "networks" | "name" | "version" | "secrets" | "configs" => {}
            k if k.starts_with("x-") => {}
            k => {
                return refuse(format!(
                    "The compose file asks for {k}, which apps on this box cannot have."
                ))
            }
        }
    }

    // Named volumes: a folder each. Anything with a driver or outside the
    // file cannot be made a folder.
    let mut named: BTreeSet<String> = BTreeSet::new();
    if let Some(Value::Object(volumes)) = top.get("volumes") {
        for (name, def) in volumes {
            if !is_volume_name(name) {
                return refuse(format!("The compose file names a strange volume ({name})."));
            }
            if let Value::Object(def) = def {
                if def.get("external").and_then(Value::as_bool) == Some(true)
                    || def.get("driver").is_some()
                    || def.get("driver_opts").is_some()
                {
                    return refuse(format!(
                        "The volume {name} asks for a driver or for something outside the app, \
                         which apps on this box cannot have."
                    ));
                }
            }
            named.insert(name.clone());
        }
    }

    // Secrets and configs: files the app shipped, mounted read-only.
    let mut shared_files: BTreeMap<(String, String), String> = BTreeMap::new();
    for kind in ["secrets", "configs"] {
        let Some(Value::Object(defs)) = top.get(kind) else {
            continue;
        };
        for (name, def) in defs {
            let file = def.get("file").and_then(Value::as_str).and_then(relative);
            match file {
                Some(f) if !f.is_empty() && shipped(&f, shipped_files) => {
                    shared_files.insert(
                        (kind.to_string(), name.clone()),
                        format!("{files_root}/{f}"),
                    );
                }
                _ => {
                    return refuse(format!(
                        "The {} {name} must be a file the app ships beside its compose file.",
                        &kind[..kind.len() - 1]
                    ))
                }
            }
        }
    }

    let Some(Value::Object(services)) = top.remove("services") else {
        return refuse("The compose file has no services.");
    };
    if services.is_empty() {
        return refuse("The compose file has no services.");
    }
    if services.len() > MAX_SERVICES {
        return refuse(format!(
            "An app here can have at most {MAX_SERVICES} services."
        ));
    }
    let names: Vec<String> = services.keys().cloned().collect();
    for n in &names {
        if !is_service_name(n) {
            return refuse(format!("The compose file names a strange service ({n})."));
        }
    }

    let mut dirs = Vec::new();
    let mut ports: Vec<(u16, Option<String>)> = Vec::new();
    let mut out = Map::new();
    for (name, svc) in services {
        let Value::Object(svc) = svc else {
            return refuse(format!("The service {name} is not a map of settings."));
        };
        let mut shaped = Map::new();
        let mut file_mounts = Vec::new();
        for (key, value) in svc {
            let k = key.as_str();
            if KEPT.contains(&k) {
                shaped.insert(key, value);
                continue;
            }
            if DROPPED.contains(&k) || k.starts_with("x-") {
                continue;
            }
            match k {
                "network_mode" if value.as_str() == Some("host") => {}
                "restart" => {
                    let ok = value.as_str().is_some_and(|r| {
                        matches!(r, "no" | "always" | "on-failure" | "unless-stopped")
                    });
                    if !ok {
                        return refuse(format!("The service {name} has a strange restart policy."));
                    }
                    shaped.insert(key, value);
                }
                "ports" | "expose" => {
                    let Value::Array(list) = value else {
                        return refuse(format!("The service {name} lists its {k} strangely."));
                    };
                    for entry in &list {
                        if let Some(p) = compose_port(entry) {
                            ports.push((p, Some(name.clone())));
                        }
                    }
                }
                "environment" => {
                    shaped.insert(key, environment(&name, value)?);
                }
                "env_file" => {
                    let list = match value {
                        Value::Array(l) => l,
                        one => vec![one],
                    };
                    let mut paths = Vec::new();
                    for entry in list {
                        let raw = match &entry {
                            Value::String(s) => Some(s.as_str()),
                            Value::Object(m) => m.get("path").and_then(Value::as_str),
                            _ => None,
                        };
                        match raw.and_then(relative) {
                            Some(f) if !f.is_empty() && shipped(&f, shipped_files) => {
                                paths.push(json!(format!("{files_root}/{f}")));
                            }
                            _ => {
                                return refuse(format!(
                                    "The service {name} reads settings from a file the app does not ship."
                                ))
                            }
                        }
                    }
                    shaped.insert(key, Value::Array(paths));
                }
                "tmpfs" => {
                    shaped.insert(key, value);
                }
                "volumes" => {
                    let Value::Array(list) = value else {
                        return refuse(format!("The service {name} lists its volumes strangely."));
                    };
                    let mut mounts = Vec::new();
                    for entry in list {
                        mounts.push(compose_mount(
                            &name,
                            &entry,
                            &named,
                            &root,
                            &files_root,
                            shipped_files,
                            &mut dirs,
                        )?);
                    }
                    shaped.insert(key, Value::Array(mounts));
                }
                "secrets" | "configs" => {
                    let Value::Array(list) = value else {
                        return refuse(format!("The service {name} lists its {k} strangely."));
                    };
                    for entry in list {
                        let (source, target) = match &entry {
                            Value::String(s) => (s.clone(), None),
                            Value::Object(m) => (
                                m.get("source")
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string(),
                                m.get("target").and_then(Value::as_str).map(str::to_string),
                            ),
                            _ => (String::new(), None),
                        };
                        let Some(path) = shared_files.get(&(k.to_string(), source.clone())) else {
                            return refuse(format!(
                                "The service {name} asks for the {} {source}, which the compose file does not define.",
                                &k[..k.len() - 1]
                            ));
                        };
                        let target = target.unwrap_or_else(|| {
                            if k == "secrets" {
                                format!("/run/secrets/{source}")
                            } else {
                                format!("/{source}")
                            }
                        });
                        let target = if target.starts_with('/') {
                            target
                        } else {
                            format!("/run/secrets/{target}")
                        };
                        file_mounts.push(json!({
                            "type": "bind", "source": path, "target": target, "read_only": true,
                        }));
                    }
                }
                _ => {
                    return refuse(format!(
                        "The service {name} asks for {k}, which apps on this box cannot have."
                    ))
                }
            }
        }
        if !file_mounts.is_empty() {
            let mounts = shaped.entry("volumes").or_insert_with(|| json!([]));
            if let Value::Array(m) = mounts {
                m.extend(file_mounts);
            }
        }
        if !shaped.get("image").is_some_and(Value::is_string) {
            return refuse(format!(
                "The service {name} names no image. Apps here are not built on the box."
            ));
        }
        shaped
            .entry("restart")
            .or_insert_with(|| json!("unless-stopped"));
        harden(&mut shaped, uid, &names);
        out.insert(name, Value::Object(shaped));
    }

    UnitText::new(&out).check()?;
    let (compose, all, primary) = finish(out, ports, wanted, ctx)?;
    dirs.sort();
    dirs.dedup();
    Ok(Project {
        compose,
        files: Vec::new(),
        dirs,
        scratch: Vec::new(),
        ports: all,
        primary,
        images,
    })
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
    files_root: &str,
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
    // An anonymous volume lives in the user's image store and goes with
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
        let path = if rel.is_empty() {
            files_root.to_string()
        } else {
            format!("{files_root}/{rel}")
        };
        return Ok(
            json!({ "type": "bind", "source": path, "target": target, "read_only": read_only }),
        );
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
mod tests {
    use super::*;

    fn ctx() -> ShapeCtx {
        ShapeCtx {
            release: "board".into(),
            run_as: RunAs::Notshared,
            reserved: vec![8082, 3000],
            taken: vec![(9000, "other".into())],
            front_port: Some(30001),
        }
    }

    fn compose(doc: Value) -> Result<Project, Refusal> {
        shape_compose(
            doc,
            &ctx(),
            &[
                "site/index.html".into(),
                "app.env".into(),
                "db-password".into(),
            ],
        )
    }

    #[test]
    fn a_compose_service_runs_on_the_host_network_as_notshared_and_nothing_more() {
        let p = compose(json!({
            "x-losos": { "title": "Board", "port": 8080 },
            "services": {
                "web": {
                    "image": "docker.io/library/nginx:1.27-alpine",
                    "user": "0",
                    "container_name": "mine",
                    "ports": ["80:8080"],
                    "environment": { "MODE": "prod", "WORKERS": 4, "UNSET": null },
                    "volumes": ["data:/var/lib/board", "./site:/usr/share/nginx/html:ro", "/tmp/cache"],
                    "depends_on": ["db"],
                },
                "db": {
                    "image": "docker.io/library/postgres:17",
                    "expose": [5432],
                    "environment": ["POSTGRES_PASSWORD=secret", "FROM_SHELL"],
                    "restart": "always",
                },
            },
            "volumes": { "data": {} },
        }))
        .unwrap();
        let web = &p.compose["services"]["web"];
        assert_eq!(web["network_mode"], "host");
        assert_eq!(web["user"], "1000:1000");
        assert_eq!(web["userns_mode"], "keep-id");
        assert_eq!(web["cap_drop"], json!(["ALL"]));
        assert_eq!(web["security_opt"], json!(["no-new-privileges"]));
        assert_eq!(web["restart"], "unless-stopped");
        assert_eq!(web["extra_hosts"], json!(["web:127.0.0.1", "db:127.0.0.1"]));
        assert!(web.get("container_name").is_none());
        assert!(web.get("ports").is_none());
        assert_eq!(
            web["environment"],
            json!({ "MODE": "prod", "WORKERS": "4" })
        );
        assert_eq!(
            web["volumes"],
            json!([
                { "type": "bind", "source": "/home/notshared/data/apps/board/data", "target": "/var/lib/board", "read_only": false },
                { "type": "bind", "source": "/var/lib/losos-podman/notshared/projects/board/files/site", "target": "/usr/share/nginx/html", "read_only": true },
                { "type": "volume", "target": "/tmp/cache" },
            ])
        );
        let db = &p.compose["services"]["db"];
        assert_eq!(db["restart"], "always");
        assert_eq!(db["environment"], json!({ "POSTGRES_PASSWORD": "secret" }));
        assert_eq!(p.compose["name"], "losos-board");
        assert_eq!(p.compose["x-podman"], json!({ "in_pod": false }));
        assert_eq!(p.dirs, vec!["/home/notshared/data/apps/board/data"]);
        assert_eq!(p.ports, vec![5432, 8080]);
        assert_eq!(p.primary, Some(8080));
    }

    #[test]
    fn the_box_picks_the_web_port_when_the_app_names_none() {
        let p = compose(json!({ "services": {
            "api": { "image": "a", "expose": ["7000"] },
            "ui": { "image": "b", "ports": [{ "target": 8443, "published": 443 }, "5353:5353/udp"] },
        }}))
        .unwrap();
        assert_eq!(p.ports, vec![7000, 8443]);
        // A service called ui or web is the one with the page.
        assert_eq!(p.primary, Some(8443));
    }

    #[test]
    fn what_reaches_past_the_rules_refuses_with_the_service_named() {
        for (svc, why) in [
            (json!({ "image": "a", "privileged": true }), "privileged"),
            (json!({ "image": "a", "cap_add": ["NET_ADMIN"] }), "cap_add"),
            (json!({ "image": "a", "devices": ["/dev/sda"] }), "devices"),
            (json!({ "image": "a", "pid": "host" }), "pid"),
            (
                json!({ "image": "a", "network_mode": "bridge" }),
                "network_mode",
            ),
            (json!({ "build": "." }), "build"),
            (
                json!({ "image": "a", "volumes": ["/etc:/host-etc"] }),
                "/etc",
            ),
            (json!({ "image": "a", "volumes": ["../up:/x"] }), "../up"),
            (
                json!({ "image": "a", "volumes": ["./missing:/x"] }),
                "does not ship",
            ),
            (
                json!({ "image": "a", "volumes": ["nodef:/x"] }),
                "does not define",
            ),
            (json!({ "image": "a", "ports": ["80"] }), "port 80"),
            (
                json!({ "image": "a", "ports": ["8082"] }),
                "keeps for itself",
            ),
            (
                json!({ "image": "a", "ports": ["9000"] }),
                "other already uses",
            ),
            (
                json!({ "image": "a", "env_file": "/etc/shadow" }),
                "does not ship",
            ),
        ] {
            let e = compose(json!({ "services": { "web": svc } })).unwrap_err();
            assert!(e.0.contains(why), "{why}: {e}");
        }
        let e = compose(json!({ "services": {}, "include": ["x.yaml"] })).unwrap_err();
        assert!(e.0.contains("include"), "{e}");
        let e = compose(json!({ "services": { "w": { "image": "a" } }, "volumes": { "v": { "external": true } } })).unwrap_err();
        assert!(e.0.contains("outside the app"), "{e}");
        let e = compose(json!({ "x-losos": { "images": ["/home/x.tar"] }, "services": { "w": { "image": "a" } } })).unwrap_err();
        assert!(e.0.contains("Nix store"), "{e}");
    }

    #[test]
    fn secrets_and_env_files_are_files_the_app_ships_mounted_read_only() {
        let p = compose(json!({
            "services": { "db": {
                "image": "postgres",
                "env_file": ["./app.env"],
                "secrets": ["pw", { "source": "pw", "target": "/etc/pw" }],
            }},
            "secrets": { "pw": { "file": "./db-password" } },
        }))
        .unwrap();
        let db = &p.compose["services"]["db"];
        let files = "/var/lib/losos-podman/notshared/projects/board/files";
        assert_eq!(db["env_file"], json!([format!("{files}/app.env")]));
        assert_eq!(
            db["volumes"],
            json!([
                { "type": "bind", "source": format!("{files}/db-password"), "target": "/run/secrets/pw", "read_only": true },
                { "type": "bind", "source": format!("{files}/db-password"), "target": "/etc/pw", "read_only": true },
            ])
        );
        let e = compose(json!({ "services": { "db": { "image": "p", "secrets": ["nope"] } } }))
            .unwrap_err();
        assert!(e.0.contains("does not define"), "{e}");
        let e = compose(json!({ "services": { "db": { "image": "p" } }, "secrets": { "pw": { "environment": "X" } } })).unwrap_err();
        assert!(e.0.contains("must be a file"), "{e}");
    }

    #[test]
    fn nix_built_images_are_listed_for_loading() {
        let p = compose(json!({
            "x-losos": { "images": ["/nix/store/abc-board.tar.gz"] },
            "services": { "w": { "image": "losos.local/board:1" } },
        }))
        .unwrap();
        assert_eq!(p.images, vec!["/nix/store/abc-board.tar.gz"]);
    }

    #[test]
    fn relative_paths_stay_inside_the_app() {
        assert_eq!(relative("./site/").as_deref(), Some("site"));
        assert_eq!(relative(".").as_deref(), Some(""));
        assert_eq!(relative("a/b").as_deref(), Some("a/b"));
        assert!(relative("../x").is_none());
        assert!(relative("a/../../x").is_none());
        assert!(relative("/etc").is_none());
        assert!(relative("~/x").is_none());
    }

    #[test]
    fn every_service_carries_the_route_to_the_apps_lan_port() {
        let p = compose(json!({
            "x-losos": { "port": 8080 },
            "services": {
                "web": {
                    "image": "a",
                    "ports": ["8080"],
                    "labels": {
                        "com.example.team": "board",
                        "traefik.http.routers.steal.entrypoints": "port-30000",
                        "traefik.http.routers.app-board.middlewares": "",
                        "losos.app": "other",
                    },
                },
                "db": { "image": "b", "labels": ["traefik.enable=true", "tier=db"] },
            },
        }))
        .unwrap();
        for (name, svc) in p.compose["services"].as_object().unwrap() {
            let l = &svc["labels"];
            assert_eq!(l["traefik.enable"], "true", "{name}");
            assert_eq!(
                l["traefik.http.routers.app-board.entrypoints"], "port-30001",
                "{name}"
            );
            assert_eq!(
                l["traefik.http.routers.app-board.rule"], "PathPrefix(`/`)",
                "{name}"
            );
            assert_eq!(
                l["traefik.http.routers.app-board.middlewares"], "lan-only@file",
                "{name}"
            );
            assert_eq!(
                l["traefik.http.routers.app-board.service"], "app-board",
                "{name}"
            );
            assert_eq!(
                l["traefik.http.services.app-board.loadbalancer.server.port"], "8080",
                "{name}"
            );
            assert_eq!(l["losos.app"], "board", "{name}");
            // Nothing of the app's own under traefik. survives.
            let theirs: Vec<&String> = l
                .as_object()
                .unwrap()
                .keys()
                .filter(|k| {
                    k.starts_with("traefik.") && !k.contains("app-board") && *k != "traefik.enable"
                })
                .collect();
            assert!(theirs.is_empty(), "{name}: {theirs:?}");
        }
        assert_eq!(
            p.compose["services"]["web"]["labels"]["com.example.team"],
            "board"
        );
        assert_eq!(p.compose["services"]["db"]["labels"]["tier"], "db");
    }

    #[test]
    fn an_app_without_a_lan_port_or_a_page_is_left_unrouted() {
        let own = ShapeCtx {
            front_port: None,
            ..ctx()
        };
        let p = shape_compose(
            json!({ "services": { "web": { "image": "a", "ports": ["8080"] } } }),
            &own,
            &[],
        )
        .unwrap();
        let l = &p.compose["services"]["web"]["labels"];
        assert_eq!(l["traefik.enable"], "false");
        assert_eq!(l["losos.app"], "board");
        assert!(l.get("traefik.http.routers.app-board.rule").is_none());

        // A worker with no port at all: nothing to route to.
        let p = compose(json!({ "services": { "worker": { "image": "a" } } })).unwrap();
        assert_eq!(
            p.compose["services"]["worker"]["labels"]["traefik.enable"],
            "false"
        );
    }

    #[test]
    fn labels_that_are_not_text_are_refused() {
        let e = compose(json!({
            "services": { "web": { "image": "a", "labels": { "n": { "deep": 1 } } } },
        }))
        .unwrap_err();
        assert!(e.0.contains("label n"), "{e}");
        let e =
            compose(json!({ "services": { "web": { "image": "a", "labels": 3 } } })).unwrap_err();
        assert!(e.0.contains("labels strangely"), "{e}");
    }
}
