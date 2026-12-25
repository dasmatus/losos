//! How an install runs. A catalogue's install reference is display text
//! ("npm:@scope/pkg", "npx -y pkg", "postgres:latest"); the sync worker in
//! modules/store/ takes a runtime and a package it checks itself. This
//! is the one translation between the two.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use crate::{package::Package, CuratedMcp, Invalid, StoreItem, StoreKind};

/// The runtimes the sync worker starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Runtime {
    Npm,
    Pip,
    Cargo,
    Oci,
    DockerHub,
}

impl Runtime {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Pip => "pip",
            Self::Cargo => "cargo",
            Self::Oci => "oci",
            Self::DockerHub => "dockerhub",
        }
    }

    /// The runtime an install reference's scheme or runner names.
    fn named(word: &str) -> Option<Self> {
        match word.to_ascii_lowercase().as_str() {
            "npm" | "npx" | "bunx" => Some(Self::Npm),
            "pypi" | "pip" | "uvx" => Some(Self::Pip),
            "cargo" => Some(Self::Cargo),
            "docker" | "podman" => Some(Self::Oci),
            _ => None,
        }
    }

    fn longest(self) -> usize {
        match self {
            Self::Npm => 214,
            Self::Pip | Self::Cargo => 200,
            Self::Oci | Self::DockerHub => 300,
        }
    }

    /// The package as this runtime's worker takes it, or `None` if refused.
    fn package(self, raw: &str) -> Option<String> {
        let package = match self {
            Self::Oci | Self::DockerHub => Launch::qualified_image(raw)?,
            Self::Npm | Self::Pip | Self::Cargo => raw.to_string(),
        };
        let reads = match self {
            Self::Npm => Package::new(&package).is_npm(),
            Self::Pip => Package::new(&package).is_pip(),
            Self::Cargo => Package::new(&package).is_cargo(),
            Self::Oci | Self::DockerHub => Package::new(&package).is_image(),
        };
        (package.len() <= self.longest() && reads).then_some(package)
    }
}

/// What the sync worker starts for one install.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(package, command), copy(runtime))]
pub struct Launch {
    runtime: Runtime,
    /// The package, or the image with its registry and tag.
    package: String,
    /// The program and its arguments; empty for the package's default.
    command: Vec<String>,
}

impl Launch {
    fn of_package(runtime: Runtime, raw: &str) -> Option<Self> {
        let package = runtime.package(raw)?;
        Some(Self {
            runtime,
            package,
            command: Vec::new(),
        })
    }

    /// An image with its registry and tag spelled out, as rootless Podman
    /// resolves it without a prompt: `postgres` becomes
    /// `docker.io/library/postgres:latest`. `None` for a path trick.
    fn qualified_image(raw: &str) -> Option<String> {
        let raw = raw.trim();
        let first = raw.split('/').next().unwrap_or("");
        let has_registry = raw.contains('/')
            && (first.contains('.') || first.contains(':') || first == "localhost");
        let full = match (has_registry, raw.contains('/')) {
            (true, _) => raw.to_string(),
            (false, true) => format!("docker.io/{raw}"),
            (false, false) => format!("docker.io/library/{raw}"),
        };
        let last = full.rsplit('/').next().unwrap_or("");
        let full = if last.contains(':') || last.contains('@') {
            full
        } else {
            format!("{full}:latest")
        };
        (!full.contains("//") && !full.contains("..")).then_some(full)
    }

    /// An MCP reference: `scheme:package`, or a runner command whose first
    /// word that is not a flag is the package (`npx -y pkg`).
    fn of_mcp_ref(raw: &str) -> Option<Self> {
        if let Some((scheme, rest)) = raw.split_once(':') {
            if let Some(runtime) = Runtime::named(scheme) {
                return Self::of_package(runtime, rest);
            }
        }
        let (runner, rest) = raw.split_once(char::is_whitespace)?;
        let runtime =
            Runtime::named(runner).filter(|named| matches!(named, Runtime::Npm | Runtime::Pip))?;
        let package = rest
            .split_whitespace()
            .find(|word| !word.starts_with('-'))?;
        Self::of_package(runtime, package)
    }

    /// How the box runs a catalogue entry, or `None` when it cannot: the
    /// rule the MCP list filters by and the install records by.
    #[must_use]
    pub fn of(item: &StoreItem) -> Option<Self> {
        let raw = item.install_ref().trim();
        match item.kind() {
            StoreKind::Service => Self::of_package(Runtime::DockerHub, raw),
            StoreKind::Mcp => {
                // `local:` is the registry's marker for a command run on the box.
                let raw = raw.strip_prefix("local:").unwrap_or(raw).trim();
                let mut found = Self::of_mcp_ref(raw)?;
                if let Some(curated) = CuratedMcp::matching(item.id(), raw) {
                    found.command = curated
                        .command()
                        .iter()
                        .map(|word| (*word).to_string())
                        .collect();
                }
                Some(found)
            }
            StoreKind::Skill | StoreKind::Config | StoreKind::Template => None,
        }
    }

    /// How an install of `item` runs: nothing for a kind that runs nothing.
    ///
    /// # Errors
    /// An MCP or a service that names no package or image the box can run.
    pub fn needed(item: &StoreItem) -> Result<Option<Self>, Invalid> {
        match item.kind() {
            StoreKind::Mcp | StoreKind::Service => Self::of(item).map(Some).ok_or_else(|| {
                Invalid::new("this box cannot run that entry: it names no package or image".into())
            }),
            StoreKind::Skill | StoreKind::Config | StoreKind::Template => Ok(None),
        }
    }
}
