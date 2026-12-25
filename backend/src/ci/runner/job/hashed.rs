//! GitHub's `hashFiles` over a job's workspace.

use crate::ci::runner::beneath::Beneath;
use losos_ci_core::runner::hashing::HashPatterns;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The workspace whose files are hashed.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct Hashed<'a>(&'a Path);

impl Hashed<'_> {
    /// GitHub's `hashFiles`: SHA-256 over the SHA-256 of each matching file,
    /// in path order; empty when nothing matches.
    pub(super) fn files(&self, patterns: &[String]) -> String {
        let workspace = self.0;
        let mut files: Vec<(String, PathBuf)> = walkdir::WalkDir::new(workspace)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_file())
            .filter_map(|entry| {
                let rel = entry
                    .path()
                    .strip_prefix(workspace)
                    .ok()?
                    .to_string_lossy()
                    .into_owned();
                Some((rel, entry.path().to_path_buf()))
            })
            .filter(|(rel, _)| HashPatterns::new(patterns).take(rel))
            .collect();
        if files.is_empty() {
            return String::new();
        }
        files.sort();
        let mut all = ring::digest::Context::new(&ring::digest::SHA256);
        for (_, path) in files {
            if let Ok(bytes) = Beneath::new(workspace).read(&path) {
                all.update(ring::digest::digest(&ring::digest::SHA256, &bytes).as_ref());
            }
        }
        all.finish()
            .as_ref()
            .iter()
            .fold(String::new(), |mut out, byte| {
                let _ = write!(out, "{byte:02x}");
                out
            })
    }
}
