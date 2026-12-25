//! Artifact keys and where their pins live.

use crate::prelude::*;
use std::fs;
use std::io::{BufRead as _, BufReader};
use std::path::PathBuf;

use speedrun_core::hash::ObjectId;

use crate::error::{Fail, Result};
use crate::repo::Repo;

pub(crate) trait CacheNames {
    fn key_id(&self) -> String;

    fn check_name(&self) -> Result<()>;
}

impl CacheNames for str {
    fn key_id(&self) -> String {
        ObjectId::from_bytes(self.as_bytes()).to_hex()
    }

    fn check_name(&self) -> Result<()> {
        // Artifact names are single path components, like workspaces.
        self.valid_workspace_name().map_err(|_| {
            Fail::new(
                "speedrun::bad-artifact-name",
                format!("invalid artifact name {self:?}"),
            )
            .help("use letters, digits, '-', '_' or '.' ('main' is reserved for workspaces)")
        })
    }
}

pub(crate) trait FileKey {
    /// `cache key [FILE...]`: hash stdin, or the named files with their
    /// paths, so scripts can build a lockfile-identity key.
    fn key_from_files(&self) -> Result<String>;
}

impl FileKey for [std::path::PathBuf] {
    fn key_from_files(&self) -> Result<String> {
        let mut hasher = ObjectId::hasher();
        if self.is_empty() {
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
        for f in self {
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
}

impl Repo {
    pub(crate) fn cache_ref_dir(&self, name: &str) -> PathBuf {
        self.common().join("refs/artifacts").join(name)
    }

    pub(crate) fn artifact_trees(&self) -> Vec<(String, String, speedrun_core::ObjectId)> {
        let mut out = Vec::new();
        let root = self.common().join("refs/artifacts");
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
}
