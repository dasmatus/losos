//! Cache keys and the cargo target folder a check builds in.

use crate::prelude::*;
use std::fs;
use std::path::PathBuf;

use speedrun_core::check::CheckJob;
use speedrun_core::hash::ObjectId;
use speedrun_core::tree::FileMap;

use crate::repo::Repo;

impl Repo {
    pub(crate) fn cargo_target_dir(&self, job: &CheckJob, rustc_id: &str) -> Option<PathBuf> {
        if *job.program() != "cargo" {
            return None;
        }
        let mode = match job.args().first().map(std::string::String::as_str) {
            Some(m @ ("test" | "clippy")) => m.to_string(),
            _ => return None,
        };
        let cwd_name = job.cwd().as_deref().unwrap_or("");
        let slug: String = if cwd_name.is_empty() {
            "root".to_string()
        } else {
            cwd_name.replace('/', "-")
        };
        // Namespaced by worktree, package, mode and toolchain: a target
        // dir shared across worktrees anchors cargo's dep-info to the
        // first builder's absolute paths and can run another worktree's
        // stale test binary.
        let material = format!(
            "{}|{}|{}|{}",
            self.root().display(),
            cwd_name,
            mode,
            rustc_id
        );
        let short = &ObjectId::from_bytes(material.as_bytes()).to_hex()[..12];
        let dir = self
            .common()
            .join("cache/cargo")
            .join(format!("{slug}-{mode}-{short}"));
        let _ = fs::create_dir_all(&dir);
        Some(dir)
    }
}

/// The environment variables that change what a check produces.
#[derive(Clone, Copy)]
pub(crate) enum KeyEnv {
    Rustflags,
    CargoEncodedRustflags,
    Rustdocflags,
    CargoIncremental,
    Cc,
    Cxx,
    Cflags,
    Cxxflags,
    SourceDateEpoch,
    CargoNetOffline,
    RustcWrapper,
    RustcWorkspaceWrapper,
    CargoBuildTarget,
}

impl NameSet for KeyEnv {
    fn all() -> &'static [Self] {
        &[
            Self::Rustflags,
            Self::CargoEncodedRustflags,
            Self::Rustdocflags,
            Self::CargoIncremental,
            Self::Cc,
            Self::Cxx,
            Self::Cflags,
            Self::Cxxflags,
            Self::SourceDateEpoch,
            Self::CargoNetOffline,
            Self::RustcWrapper,
            Self::RustcWorkspaceWrapper,
            Self::CargoBuildTarget,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Rustflags => "RUSTFLAGS",
            Self::CargoEncodedRustflags => "CARGO_ENCODED_RUSTFLAGS",
            Self::Rustdocflags => "RUSTDOCFLAGS",
            Self::CargoIncremental => "CARGO_INCREMENTAL",
            Self::Cc => "CC",
            Self::Cxx => "CXX",
            Self::Cflags => "CFLAGS",
            Self::Cxxflags => "CXXFLAGS",
            Self::SourceDateEpoch => "SOURCE_DATE_EPOCH",
            Self::CargoNetOffline => "CARGO_NET_OFFLINE",
            Self::RustcWrapper => "RUSTC_WRAPPER",
            Self::RustcWorkspaceWrapper => "RUSTC_WORKSPACE_WRAPPER",
            Self::CargoBuildTarget => "CARGO_BUILD_TARGET",
        }
    }
}

pub(crate) trait JobKey {
    fn cache_key(&self, relevant: &[String], files: &FileMap, version: &str) -> String;
}

impl JobKey for CheckJob {
    fn cache_key(&self, relevant: &[String], files: &FileMap, version: &str) -> String {
        let mut buf: Vec<u8> = Vec::new();
        buf.push_segment("speedrun-check-v2");
        buf.push_segment(self.program());
        for a in self.args() {
            buf.push_segment(a);
        }
        buf.push_segment(self.cwd().as_deref().unwrap_or(""));
        buf.push_segment(version);
        for name in KeyEnv::all().iter().map(|v| v.name()) {
            if let Ok(v) = std::env::var(name) {
                buf.push_segment(&format!("{name}={v}"));
            }
        }
        for path in relevant {
            if let Some((_, blob)) = files.get(path) {
                buf.push_segment(path);
                buf.push_segment(&blob.to_hex());
            }
        }
        ObjectId::from_bytes(&buf).to_hex()
    }
}

/// Appending length-prefixed strings, so no two lists encode alike.
pub(crate) trait LengthPrefixed {
    fn push_segment(&mut self, s: &str);
}

impl LengthPrefixed for Vec<u8> {
    fn push_segment(&mut self, s: &str) {
        self.extend_from_slice(&(s.len() as u64).to_be_bytes());
        self.extend_from_slice(s.as_bytes());
    }
}
