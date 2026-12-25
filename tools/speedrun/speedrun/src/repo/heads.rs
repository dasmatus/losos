//! Workspace heads, remotes and the names a workspace may take.

use super::Repo;
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;

// Workspace heads: reading and moving each workspace's ref.
impl Repo {
    pub(crate) fn head_id(&self) -> Result<Option<ObjectId>> {
        self.workspace_head(self.workspace())
    }

    pub(crate) fn workspace_head(&self, name: &str) -> Result<Option<ObjectId>> {
        let path = self.ref_path(name);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(ObjectId::from_hex(text.trim()).map_err(Fail::from)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub(crate) fn set_workspace_head(&self, name: &str, id: ObjectId) -> Result<()> {
        self.ref_path(name).write_ref(id)
    }

    pub(crate) fn set_head(&self, id: ObjectId) -> Result<()> {
        self.set_workspace_head(self.workspace(), id)
    }

    /// Every workspace name known here: `main`, linked worktree
    /// directories and ref files, unioned (a workspace whose
    /// worktree was deleted by hand still has a ref worth keeping).
    pub(crate) fn workspace_names(&self) -> BTreeSet<String> {
        let mut names: BTreeSet<String> = BTreeSet::from(["main".to_string()]);
        let linked = self.main_root().join(".workspaces");
        if let Ok(rd) = fs::read_dir(&linked) {
            for e in rd.flatten() {
                // file_type comes free with getdents; path().is_dir()
                // would stat every entry.
                if e.file_type().is_ok_and(|f| f.is_dir()) {
                    names.insert(e.file_name().to_string_lossy().into_owned());
                }
            }
        }
        let refs = self.common().join("refs/workspaces");
        if let Ok(rd) = fs::read_dir(&refs) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().ends_with(".tmp") {
                    continue;
                }
                names.insert(e.file_name().to_string_lossy().into_owned());
            }
        }
        names
    }
}

// Named remotes and the arguments that may name one.
impl Repo {
    /// Named sync targets from `.speedrun/remotes`
    /// (`name<TAB>path-or-url` per line). A name may point at a
    /// bare speedrun directory on mesh-shared storage, or at a
    /// `LosOS` Repos URL for `sync push-git`.
    pub(crate) fn remotes(&self) -> std::collections::BTreeMap<String, String> {
        let mut out = std::collections::BTreeMap::new();
        if let Ok(text) = fs::read_to_string(self.common().join("remotes")) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((name, target)) = line.split_once('\t').or_else(|| line.split_once('='))
                {
                    out.insert(name.trim().to_string(), target.trim().to_string());
                }
            }
        }
        out
    }

    pub(crate) fn save_remotes(
        &self,
        remotes: &std::collections::BTreeMap<String, String>,
    ) -> Result<()> {
        let mut text = String::new();
        for (name, target) in remotes {
            let _ = writeln!(text, "{name}\t{target}");
        }
        let path = self.common().join("remotes");
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Resolve a sync target argument: `mesh:<name>`, a bare remote
    /// name, or the argument itself as a path/URL.
    pub(crate) fn resolve_target(&self, arg: &str) -> String {
        let remotes = self.remotes();
        if let Some(name) = arg.strip_prefix("mesh:") {
            if let Some(t) = remotes.get(name) {
                return t.clone();
            }
        }
        if let Some(t) = remotes.get(arg) {
            return t.clone();
        }
        arg.to_string()
    }
}

pub(crate) trait RefFile {
    /// Write a ref file: `<hex>\n` via a sibling temp + rename. The
    /// parent almost always exists (`init_common` made it), so only a
    /// `NotFound` pays for `create_dir_all`.
    fn write_ref(&self, id: ObjectId) -> Result<()>;
}

impl RefFile for std::path::Path {
    fn write_ref(&self, id: ObjectId) -> Result<()> {
        let tmp = self.with_extension("tmp");
        let mut text = id.to_hex();
        text.push('\n');
        match fs::write(&tmp, &text) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Some(parent) = self.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&tmp, &text)?;
            }
            Err(e) => return Err(e.into()),
        }
        fs::rename(&tmp, self)?;
        Ok(())
    }
}

pub(crate) trait WorkspaceName {
    fn valid_workspace_name(&self) -> Result<()>;
}

impl WorkspaceName for str {
    fn valid_workspace_name(&self) -> Result<()> {
        let ok = !self.is_empty()
            && self.len() <= 64
            && self != "main"
            && self != "."
            && self != ".."
            && self
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
        if ok {
            Ok(())
        } else {
            Err(Fail::new(
                "speedrun::bad-workspace-name",
                format!("invalid workspace name {self:?}"),
            )
            .help("use letters, digits, '-', '_' or '.', 64 chars at most; 'main' is taken"))
        }
    }
}
