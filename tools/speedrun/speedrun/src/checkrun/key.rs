//! Cache keys and the cargo target folder a check builds in.

use std::fs;
use std::path::PathBuf;

use speedrun_core::check::CheckJob;
use speedrun_core::hash::ObjectId;
use speedrun_core::tree::FileMap;

use crate::repo::Repo;

pub(crate) fn cargo_target_dir(repo: &Repo, job: &CheckJob, rustc_id: &str) -> Option<PathBuf> {
    if job.program != "cargo" {
        return None;
    }
    let mode = match job.args.first().map(|s| s.as_str()) {
        Some(m @ ("test" | "clippy")) => m.to_string(),
        _ => return None,
    };
    let cwd_name = job.cwd.as_deref().unwrap_or("");
    let slug: String = if cwd_name.is_empty() {
        "root".to_string()
    } else {
        cwd_name.replace('/', "-")
    };
    // Namespaced by worktree, package, mode and toolchain: a target
    // dir shared across worktrees anchors cargo's dep-info to the
    // first builder's absolute paths and can run another worktree's
    // stale test binary.
    let material = format!("{}|{}|{}|{}", repo.root.display(), cwd_name, mode, rustc_id);
    let short = &ObjectId::from_bytes(material.as_bytes()).to_hex()[..12];
    let dir = repo
        .common
        .join("cache/cargo")
        .join(format!("{slug}-{mode}-{short}"));
    let _ = fs::create_dir_all(&dir);
    Some(dir)
}

const KEY_ENV: [&str; 13] = [
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "RUSTDOCFLAGS",
    "CARGO_INCREMENTAL",
    "CC",
    "CXX",
    "CFLAGS",
    "CXXFLAGS",
    "SOURCE_DATE_EPOCH",
    "CARGO_NET_OFFLINE",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_TARGET",
];

pub(crate) fn cache_key(
    job: &CheckJob,
    relevant: &[String],
    files: &FileMap,
    version: &str,
) -> String {
    fn seg(buf: &mut Vec<u8>, s: &str) {
        buf.extend_from_slice(&(s.len() as u64).to_be_bytes());
        buf.extend_from_slice(s.as_bytes());
    }
    let mut buf: Vec<u8> = Vec::new();
    seg(&mut buf, "speedrun-check-v2");
    seg(&mut buf, &job.program);
    for a in &job.args {
        seg(&mut buf, a);
    }
    seg(&mut buf, job.cwd.as_deref().unwrap_or(""));
    seg(&mut buf, version);
    for name in KEY_ENV {
        if let Ok(v) = std::env::var(name) {
            seg(&mut buf, &format!("{name}={v}"));
        }
    }
    for path in relevant {
        if let Some((_, blob)) = files.get(path) {
            seg(&mut buf, path);
            seg(&mut buf, &blob.to_hex());
        }
    }
    ObjectId::from_bytes(&buf).to_hex()
}
