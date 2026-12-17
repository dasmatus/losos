//! `actions/upload-artifact` and `actions/download-artifact` on the runner.
//! An upload packs what `path` names into one gzipped tar and hands it to
//! the daemon, which keeps it with the run (`crate::ci::artifacts`). A
//! download unpacks what the run kept before this job, which came inside
//! the job's archive and now waits in the job's `artifacts` directory.

use super::beneath::{Kind, Packing};
use super::sandbox::Dirs;
use crate::ci::artifacts::{Artifact, Limit};
use crate::ci::glob;
use std::path::{Component, Path, PathBuf};

/// `if-no-files-found`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    Warn,
    Error,
    Ignore,
}

impl Missing {
    #[must_use]
    pub fn parse(word: &str) -> Missing {
        match word {
            "error" => Missing::Error,
            "ignore" => Missing::Ignore,
            _ => Missing::Warn,
        }
    }
}

/// The job's files as the artifact steps reach them.
pub struct Transfer<'a> {
    pub dirs: &'a Dirs,
    /// The workspace as the steps see it, `/github/workspace`.
    pub inside_workspace: &'a str,
}

impl Transfer<'_> {
    /// `p` on the host: relative to the workspace, or absolute inside it.
    fn resolve(&self, path: &str) -> Option<PathBuf> {
        let path = path.trim();
        let rel = match path.strip_prefix(self.inside_workspace) {
            Some(rest) => rest.trim_start_matches('/'),
            None if path.starts_with('/') => return None,
            None => path,
        };
        let rel = Path::new(rel);
        rel.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
            .then(|| self.dirs.workspace.join(rel))
    }

    /// The files one line of `path` names: a file, a folder, or a `*`
    /// pattern in its last part. Nothing is followed through a link.
    fn matches(&self, line: &str) -> Vec<PathBuf> {
        let Some(host) = self.resolve(line) else {
            return Vec::new();
        };
        let jail = self.dirs.beneath();
        let name = host.file_name().map(|n| n.to_string_lossy().into_owned());
        match (name, host.parent()) {
            (Some(pattern), Some(parent)) if pattern.contains('*') => jail
                .names(parent)
                .unwrap_or_default()
                .into_iter()
                .filter(|n| glob::matches(&pattern, &n.to_string_lossy()))
                .map(|n| parent.join(n))
                .collect(),
            _ if jail.kind(&host).is_some() => vec![host],
            _ => Vec::new(),
        }
    }

    /// Pack what `paths` names, one per line. `None`: nothing was found and
    /// `missing` lets that pass; the reason is the error otherwise.
    /// # Errors
    /// When reading or writing the files fails.
    pub fn pack(&self, paths: &str, missing: Missing) -> anyhow::Result<Option<Vec<u8>>> {
        let found: Vec<PathBuf> = paths
            .lines()
            .filter(|l| !l.trim().is_empty())
            .flat_map(|l| self.matches(l))
            .collect();
        if found.is_empty() {
            return match missing {
                Missing::Error => anyhow::bail!("no files were found under {paths:?}"),
                Missing::Warn | Missing::Ignore => Ok(None),
            };
        }
        let jail = self.dirs.beneath();
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::default(),
        ));
        let mut pack = Packing {
            tar: &mut tar,
            budget: Limit::Raw.get() as u64,
        };
        match found.as_slice() {
            // One folder is its contents at the top, as GitHub packs it.
            [dir] if jail.kind(dir) == Some(Kind::Folder) => {
                jail.pack(&mut pack, dir, Path::new(""))?;
            }
            _ => {
                for path in &found {
                    let name = path.file_name().map(PathBuf::from).unwrap_or_default();
                    jail.pack(&mut pack, path, &name)?;
                }
            }
        }
        let data = tar.into_inner()?.finish()?;
        if data.len() > Limit::Bytes.get() {
            anyhow::bail!(
                "the artifact is {} MiB gzipped; one keeps at most {} MiB",
                data.len() >> 20,
                Limit::Bytes.get() >> 20
            );
        }
        Ok(Some(data))
    }

    /// Unpack the run's artifact `name` into `dest`, or every one into a
    /// folder of its name when `name` is empty. Answers the names unpacked.
    /// # Errors
    /// When reading or writing the files fails.
    pub fn unpack(&self, name: &str, dest: &str) -> anyhow::Result<Vec<String>> {
        let dest = match dest.trim() {
            "" => self.dirs.workspace.clone(),
            d => self
                .resolve(d)
                .ok_or_else(|| anyhow::anyhow!("{d} is outside the workspace"))?,
        };
        let mut names: Vec<String> = std::fs::read_dir(&self.dirs.artifacts)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let file = e.file_name().to_string_lossy().into_owned();
                file.strip_suffix(".tar.gz").map(str::to_string)
            })
            .filter(|n| Artifact::valid_name(n))
            .collect();
        names.sort();
        if !name.is_empty() {
            if !names.iter().any(|n| n == name) {
                anyhow::bail!("the run has no artifact named {name}");
            }
            names = vec![name.to_string()];
        }
        for n in &names {
            let to = if name.is_empty() {
                dest.join(n)
            } else {
                dest.clone()
            };
            let jail = self.dirs.beneath();
            jail.create_dir_all(&to)?;
            let data = jail.read(&self.dirs.artifacts.join(format!("{n}.tar.gz")))?;
            jail.unpack(&data, &to, false)?;
        }
        Ok(names)
    }
}

#[cfg(test)]
mod tests;
