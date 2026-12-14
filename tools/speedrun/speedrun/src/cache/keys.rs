//! Artifact keys and where their pins live.

use std::fs;
use std::io::{BufRead as _, BufReader};
use std::path::PathBuf;

use speedrun_core::hash::ObjectId;

use crate::error::{Fail, Result};
use crate::repo::{valid_workspace_name, Repo};

pub(crate) fn key_id(material: &str) -> String {
    ObjectId::from_bytes(material.as_bytes()).to_hex()
}

/// `cache key [FILE...]`: hash stdin, or the named files with their
/// paths, so scripts can build a lockfile-identity key.
pub fn key_from_files(files: &[PathBuf]) -> Result<String> {
    let mut hasher = ObjectId::hasher();
    if files.is_empty() {
        let stdin = std::io::stdin();
        let mut reader = std::io::BufReader::new(stdin.lock());
        loop {
            let buf = reader.fill_buf()?;
            if buf.is_empty() {
                break;
            }
            let n = buf.len();
            hasher.update(buf);
            reader.consume(n);
        }
        return Ok(hasher.finalize().to_hex());
    }
    for f in files {
        let len = fs::metadata(f)?.len();
        hasher.update(f.to_string_lossy().as_bytes());
        hasher.update(&len.to_be_bytes());
        let mut reader = BufReader::new(fs::File::open(f)?);
        loop {
            let buf = reader.fill_buf()?;
            if buf.is_empty() {
                break;
            }
            let n = buf.len();
            hasher.update(buf);
            reader.consume(n);
        }
    }
    Ok(hasher.finalize().to_hex())
}

pub(crate) fn ref_dir(repo: &Repo, name: &str) -> PathBuf {
    repo.common.join("refs/artifacts").join(name)
}

pub(crate) fn check_name(name: &str) -> Result<()> {
    // Artifact names are single path components, like workspaces.
    valid_workspace_name(name).map_err(|_| {
        Fail::new(
            "speedrun::bad-artifact-name",
            format!("invalid artifact name {name:?}"),
        )
        .help("use letters, digits, '-', '_' or '.' ('main' is reserved for workspaces)")
    })
}

pub fn artifact_trees(repo: &Repo) -> Vec<(String, String, speedrun_core::ObjectId)> {
    let mut out = Vec::new();
    let root = repo.common.join("refs/artifacts");
    let Ok(names) = fs::read_dir(&root) else {
        return out;
    };
    for name_entry in names.flatten() {
        let name = name_entry.file_name().to_string_lossy().into_owned();
        let Ok(keys) = fs::read_dir(name_entry.path()) else {
            continue;
        };
        for key_entry in keys.flatten() {
            let key = key_entry.file_name().to_string_lossy().into_owned();
            if let Ok(text) = fs::read_to_string(key_entry.path()) {
                if let Ok(id) = ObjectId::from_hex(text.trim()) {
                    out.push((name.clone(), key, id));
                }
            }
        }
    }
    out.sort();
    out
}
