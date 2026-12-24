//! Which paths and groups the people file may have, so that configuration
//! someone else controls cannot steer a write or a command elsewhere.

use std::path::{Component, PathBuf};

use super::{People, DEFAULT_FILE, PEOPLE_DIR};

impl People {
    /// `/var/lib/losos-identity`, always, in a release build. A debug build, which is
    /// what `cargo test` runs as the daemon, also takes `LOSOS_PEOPLE_DIR`,
    /// so a test can keep its people file in a temporary directory.
    fn people_dir() -> PathBuf {
        #[cfg(debug_assertions)]
        if let Some(dir) = std::env::var_os("LOSOS_PEOPLE_DIR").filter(|d| !d.is_empty()) {
            return PathBuf::from(dir);
        }
        PathBuf::from(PEOPLE_DIR)
    }

    pub(super) fn sanitize_people_path(input: PathBuf) -> PathBuf {
        let base = Self::people_dir();
        let candidate = if input.is_absolute() {
            input
        } else {
            base.join(input)
        };

        if candidate
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return PathBuf::from(DEFAULT_FILE);
        }

        let Some(file_name) = candidate.file_name() else {
            return PathBuf::from(DEFAULT_FILE);
        };
        let Some(parent) = candidate.parent() else {
            return PathBuf::from(DEFAULT_FILE);
        };
        let Ok(parent_real) = std::fs::canonicalize(parent) else {
            return PathBuf::from(DEFAULT_FILE);
        };
        let Ok(base_real) = std::fs::canonicalize(&base) else {
            return PathBuf::from(DEFAULT_FILE);
        };
        let resolved = parent_real.join(file_name);
        if resolved.starts_with(&base_real) {
            resolved
        } else {
            PathBuf::from(DEFAULT_FILE)
        }
    }

    /// The people file path, but only when it is the one safe file under
    /// the trusted people directory. This keeps user-controlled config from
    /// steering file or command operations.
    pub(super) fn checked_path(&self) -> anyhow::Result<PathBuf> {
        let base = Self::people_dir();
        let candidate = if self.path.is_absolute() {
            self.path.clone()
        } else {
            base.join(&self.path)
        };
        if candidate
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
        {
            anyhow::bail!("refusing to write people file outside base directory");
        }
        let file_name = candidate
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("people file has no name"))?;
        let name = file_name
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("people file name is not valid utf-8"))?;
        let safe_name = match name {
            "users.yml" => "users.yml",
            "users.json" => "users.json",
            _ => anyhow::bail!("refusing to write unexpected people file name: {name}"),
        };
        let base_real = std::fs::canonicalize(&base).unwrap_or(base.clone());
        let parent = candidate
            .parent()
            .ok_or_else(|| anyhow::anyhow!("people file has no parent"))?;
        let parent_real = std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
        let resolved = parent_real.join(file_name);
        if resolved.starts_with(&base_real) {
            return Ok(base_real.join(safe_name));
        }
        #[cfg(debug_assertions)]
        {
            let tmp = std::fs::canonicalize(std::env::temp_dir()).unwrap_or(std::env::temp_dir());
            if resolved.starts_with(&tmp) {
                if let Ok(rel) = resolved.strip_prefix(&tmp) {
                    let mut safe = tmp.clone();
                    for c in rel.components() {
                        match c {
                            Component::Normal(seg) => {
                                let seg = seg
                                    .to_str()
                                    .ok_or_else(|| anyhow::anyhow!("unsafe people file path"))?;
                                if !seg.bytes().all(|b| {
                                    b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.'
                                }) {
                                    anyhow::bail!("unsafe people file path");
                                }
                                safe = safe.join(seg);
                            }
                            _ => anyhow::bail!("unsafe people file path"),
                        }
                    }
                    return Ok(safe);
                }
            }
        }
        anyhow::bail!("refusing to write people file outside base directory");
    }

    pub(super) fn checked_group(group: &str) -> anyhow::Result<String> {
        let ok = !group.is_empty()
            && group.len() <= 32
            && group
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
        if !ok {
            anyhow::bail!("refusing to use unsafe people file group");
        }
        Ok(group.to_string())
    }
}
