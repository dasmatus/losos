//! `actions/upload-artifact` and `actions/download-artifact` on the runner.
//! An upload packs what `path` names into one gzipped tar and hands it to
//! the daemon, which keeps it with the run (`crate::ci::artifacts`). A
//! download unpacks what the run kept before this job, which came inside
//! the job's archive and now waits in the job's `artifacts` directory.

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
    pub fn parse(s: &str) -> Missing {
        match s {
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
    fn resolve(&self, p: &str) -> Option<PathBuf> {
        let p = p.trim();
        let rel = match p.strip_prefix(self.inside_workspace) {
            Some(rest) => rest.trim_start_matches('/'),
            None if p.starts_with('/') => return None,
            None => p,
        };
        let rel = Path::new(rel);
        rel.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
            .then(|| self.dirs.workspace.join(rel))
    }

    /// The files one line of `path` names: a file, a folder, or a `*`
    /// pattern in its last part.
    fn matches(&self, line: &str) -> Vec<PathBuf> {
        let Some(host) = self.resolve(line) else {
            return Vec::new();
        };
        let name = host.file_name().map(|n| n.to_string_lossy().into_owned());
        match (name, host.parent()) {
            (Some(pattern), Some(parent)) if pattern.contains('*') => {
                let Ok(entries) = std::fs::read_dir(parent) else {
                    return Vec::new();
                };
                let mut found: Vec<PathBuf> = entries
                    .flatten()
                    .filter(|e| glob::matches(&pattern, &e.file_name().to_string_lossy()))
                    .map(|e| e.path())
                    .collect();
                found.sort();
                found
            }
            _ if host.exists() => vec![host],
            _ => Vec::new(),
        }
    }

    /// Pack what `paths` names, one per line. `None`: nothing was found and
    /// `missing` lets that pass; the reason is the error otherwise.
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
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::default(),
        ));
        tar.follow_symlinks(false);
        // One folder is its contents at the top, as GitHub packs it.
        let top: Vec<PathBuf> = match found.as_slice() {
            [dir] if dir.is_dir() => std::fs::read_dir(dir)?
                .flatten()
                .map(|e| e.path())
                .collect(),
            _ => found,
        };
        for path in &top {
            let name = path.file_name().map(PathBuf::from).unwrap_or_default();
            if path.is_dir() {
                tar.append_dir_all(&name, path)?;
            } else {
                tar.append_path_with_name(path, &name)?;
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
            std::fs::create_dir_all(&to)?;
            let data = std::fs::read(self.dirs.artifacts.join(format!("{n}.tar.gz")))?;
            super::unpack(&data, &to, false)?;
        }
        Ok(names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_goes_up_and_comes_back_down() {
        let root = std::env::temp_dir().join(format!("losos-ci-art-{}", std::process::id()));
        let dirs = Dirs::new(&root).unwrap();
        std::fs::create_dir_all(dirs.workspace.join("dist/sub")).unwrap();
        std::fs::write(dirs.workspace.join("dist/site.html"), "hi").unwrap();
        std::fs::write(dirs.workspace.join("dist/sub/a.txt"), "a").unwrap();
        let t = Transfer {
            dirs: &dirs,
            inside_workspace: "/github/workspace",
        };
        assert!(t.pack("../etc", Missing::Error).is_err());
        assert!(t.pack("nothing-here", Missing::Warn).unwrap().is_none());
        let data = t
            .pack("/github/workspace/dist", Missing::Error)
            .unwrap()
            .unwrap();
        std::fs::write(dirs.artifacts.join("site.tar.gz"), data).unwrap();
        assert_eq!(t.unpack("site", "out").unwrap(), ["site"]);
        let got = std::fs::read_to_string(dirs.workspace.join("out/sub/a.txt")).unwrap();
        assert_eq!(got, "a");
        assert!(dirs.workspace.join("out/site.html").is_file());
        assert_eq!(t.unpack("", "all").unwrap(), ["site"]);
        assert!(dirs.workspace.join("all/site/site.html").is_file());
        assert!(t.unpack("other", "").is_err());
        let _ = std::fs::remove_dir_all(root);
    }
}
