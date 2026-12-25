//! `actions/upload-artifact` and `actions/download-artifact`: what their
//! inputs ask for, and which paths they may name.

use crate::artifact::{Limit, Missing};
use crate::expr::Loose;
use crate::glob::Glob;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use serde_json::{json, Map, Value};

/// The `with` of an upload.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, paths), copy(missing))]
pub struct Upload {
    name: String,
    /// What to pack, one path a line.
    paths: String,
    missing: Missing,
}

/// The `with` of a download.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Download {
    /// Empty for every artifact of the run.
    name: String,
    /// Empty for the workspace.
    dest: String,
}

impl Upload {
    #[must_use]
    pub fn of(with: &Map<String, Value>) -> Upload {
        let get = |key: &str| with.get(key).map_or_default(Loose::to_text);
        let name = get("name");
        Upload {
            name: if name.is_empty() {
                "artifact".to_string()
            } else {
                name
            },
            paths: get("path"),
            missing: Missing::parse(&get("if-no-files-found")),
        }
    }

    /// The step's outputs.
    #[must_use]
    pub fn outputs(&self) -> Map<String, Value> {
        [("artifact-name".to_string(), json!(self.name))]
            .into_iter()
            .collect()
    }

    /// The log's word on `size` packed bytes, or on having found nothing.
    #[must_use]
    pub fn said(&self, size: Option<usize>) -> Option<String> {
        let name = &self.name;
        match size {
            Some(size) => Some(format!(
                "Uploaded {name} ({size} bytes gzipped); the run keeps it."
            )),
            None if self.missing == Missing::Ignore => None,
            None => Some(format!(
                "##[warning]No files were found for {name}; nothing was uploaded."
            )),
        }
    }

    /// # Errors
    /// When `size` gzipped bytes are more than one artifact keeps.
    pub fn fits(size: usize) -> Result<(), String> {
        if size > Limit::Bytes.get() {
            return Err(format!(
                "the artifact is {} MiB gzipped; one keeps at most {} MiB",
                size >> 20,
                Limit::Bytes.get() >> 20
            ));
        }
        Ok(())
    }
}

impl Download {
    #[must_use]
    pub fn of(with: &Map<String, Value>) -> Download {
        let get = |key: &str| with.get(key).map_or_default(Loose::to_text);
        Download {
            name: get("name"),
            dest: get("path"),
        }
    }

    /// The step's outputs: where the files are now.
    #[must_use]
    pub fn outputs(&self, workspace: &str) -> Map<String, Value> {
        let path = if self.dest.is_empty() {
            workspace
        } else {
            &self.dest
        };
        [("download-path".to_string(), json!(path))]
            .into_iter()
            .collect()
    }

    /// Which of the run's artifacts, `names`, the step unpacks, in order.
    /// # Errors
    /// When the run has none by the name asked for.
    pub fn pick(name: &str, mut names: Vec<String>) -> Result<Vec<String>, String> {
        names.sort();
        if name.is_empty() {
            return Ok(names);
        }
        if !names.iter().any(|kept| kept == name) {
            return Err(format!("the run has no artifact named {name}"));
        }
        Ok(vec![name.to_string()])
    }
}

/// A path a step names, held to the workspace.
pub struct StepPath;

impl StepPath {
    /// `path` relative to the workspace, which the steps see at `inside`.
    /// `None` for one outside it.
    #[must_use]
    pub fn relative<'a>(path: &'a str, inside: &str) -> Option<&'a str> {
        let path = path.trim();
        let path = match path.strip_prefix(inside) {
            Some(rest) => rest.trim_start_matches('/'),
            None if path.starts_with('/') => return None,
            None => path,
        };
        path.split('/').all(|part| part != "..").then_some(path)
    }

    /// Whether the last part of a path is a pattern rather than a name.
    #[must_use]
    pub fn is_pattern(name: &str) -> bool {
        name.contains('*')
    }

    /// Whether a file called `name` matches it.
    #[must_use]
    pub fn matches(pattern: &str, name: &str) -> bool {
        Glob::matches(pattern, name)
    }
}

#[cfg(test)]
mod tests;
