//! How an install runs.
//!
//! A catalogue's install reference is display text ("npm:@scope/pkg", "npx -y
//! pkg", "postgres:latest"); the sync worker in modules/quadlets.nix takes a
//! runtime and a package it checks against its own allowlists. This is the
//! one translation between the two, so a record lososd writes is a record the
//! worker runs.

use super::{id_for, StoreItem, StoreKind};

/// What the sync worker starts for one install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    /// `npm`, `pip`, `cargo`, `oci` or `dockerhub`.
    pub runtime: &'static str,
    /// The package, or the image with its registry and tag.
    pub package: String,
    /// The program and its arguments; empty for the package's default.
    pub command: Vec<String>,
}

fn npm_package(raw: &str) -> bool {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"^(@[a-z0-9][a-z0-9._-]*/)?[a-z0-9][a-z0-9._-]*(@[A-Za-z0-9._+-]+)?$")
            .expect("npm package pattern")
    })
    .is_match(raw)
        && raw.len() <= 214
}

fn pip_package(raw: &str) -> bool {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]*(==[A-Za-z0-9._+!-]+)?$")
            .expect("pip package pattern")
    })
    .is_match(raw)
        && raw.len() <= 200
}

fn cargo_crate(raw: &str) -> bool {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"^[a-z0-9][a-z0-9_-]{0,63}(@[A-Za-z0-9._+-]+)?$")
            .expect("cargo crate pattern")
    })
    .is_match(raw)
}

/// An image reference with its registry and tag spelled out, the way
/// rootless Podman resolves it without a short-name prompt: `postgres`
/// becomes `docker.io/library/postgres:latest`. `None` for anything the
/// sync worker's reference check would refuse.
pub fn qualified_image(raw: &str) -> Option<String> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        regex::Regex::new(
            r"^[a-z0-9][a-z0-9._/-]{0,200}(:[A-Za-z0-9._-]{1,64})?(@sha256:[0-9a-f]{64})?$",
        )
        .expect("image pattern")
    });
    let raw = raw.trim();
    let first = raw.split('/').next().unwrap_or("");
    let has_registry =
        raw.contains('/') && (first.contains('.') || first.contains(':') || first == "localhost");
    let full = if has_registry {
        raw.to_string()
    } else if raw.contains('/') {
        format!("docker.io/{raw}")
    } else {
        format!("docker.io/library/{raw}")
    };
    let last = full.rsplit('/').next().unwrap_or("");
    let full = if last.contains(':') || last.contains('@') {
        full
    } else {
        format!("{full}:latest")
    };
    (re.is_match(&full) && !full.contains("//") && !full.contains("..")).then_some(full)
}

/// The package a runner command names: the first word after the runner
/// that is not a flag (`npx -y pkg` is `pkg`).
fn runner_package(rest: &str) -> Option<&str> {
    rest.split_whitespace().find(|word| !word.starts_with('-'))
}

/// How the box runs a catalogue entry, or `None` when it cannot: the rule
/// the MCP list filters by and the install records by.
pub fn launch_of(item: &StoreItem) -> Option<Launch> {
    let raw = item.install_ref.trim();
    let launch = |runtime, package: String| Launch {
        runtime,
        package,
        command: Vec::new(),
    };
    match item.kind {
        StoreKind::Service => qualified_image(raw).map(|image| launch("dockerhub", image)),
        StoreKind::Mcp => {
            // `local:` is the registry's marker for a command run on the box.
            let raw = raw.strip_prefix("local:").unwrap_or(raw).trim();
            let (scheme, rest) = raw.split_once(':').unwrap_or(("", raw));
            let mut found = match scheme.to_ascii_lowercase().as_str() {
                "npm" => npm_package(rest).then(|| launch("npm", rest.to_string())),
                "pypi" | "pip" => pip_package(rest).then(|| launch("pip", rest.to_string())),
                "cargo" => cargo_crate(rest).then(|| launch("cargo", rest.to_string())),
                "docker" | "podman" => qualified_image(rest).map(|image| launch("oci", image)),
                _ => {
                    let mut words = raw.splitn(2, char::is_whitespace);
                    let runner = words.next().unwrap_or("");
                    let rest = words.next().unwrap_or("");
                    let package = runner_package(rest);
                    match runner {
                        "npx" | "bunx" => package
                            .filter(|p| npm_package(p))
                            .map(|p| launch("npm", p.to_string())),
                        "uvx" => package
                            .filter(|p| pip_package(p))
                            .map(|p| launch("pip", p.to_string())),
                        _ => None,
                    }
                }
            }?;
            if let Some((.., command)) =
                super::curated_mcps::CURATED_MCPS
                    .iter()
                    .find(|(name, _, install, _, _)| {
                        item.id == id_for("mcp:curated", name) || *install == raw
                    })
            {
                found.command = command.iter().map(|w| (*w).to_string()).collect();
            }
            Some(found)
        }
        StoreKind::Skill | StoreKind::Config => None,
    }
}
