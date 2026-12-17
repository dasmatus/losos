//! Finding a `uses:` action: in the workspace, or downloaded from GitHub
//! once per job, and reading its `action.yml`.

use super::{split_uses, Engine};
use crate::ci::workflow::yaml_to_json;
use serde_json::Value;
use std::path::{Path, PathBuf};

impl Engine<'_, '_> {
    /// The action's directory on the host and inside, downloaded first
    /// when it comes from GitHub.
    pub(super) fn locate(&mut self, uses: &str) -> Option<(PathBuf, String)> {
        let inside = self.job.sandbox.inside().clone();
        if let Some(rel) = uses.strip_prefix("./") {
            if rel.split('/').any(|part| part == "..") {
                self.log("##[error]A local action stays inside the workspace.");
                return None;
            }
            // Relative to the workspace, inside a composite action too.
            return Some((
                self.job.dirs.workspace.join(rel),
                format!("{}/{}", inside.workspace, rel.trim_end_matches('/')),
            ));
        }
        let Some((repo, git_ref, sub)) = split_uses(uses) else {
            self.log(&format!(
                "##[error]{uses} is not owner/repo@ref, ./path or docker://image."
            ));
            return None;
        };
        let dir = format!("{repo}/{git_ref}");
        let host = self.job.dirs.actions.join(&dir);
        if !host.exists() {
            self.log(&format!("Downloading {repo}@{git_ref} from GitHub"));
            let jail = self.job.dirs.beneath();
            let made = jail.create_dir_all(&host).map_err(Into::into);
            let fetched = made.and_then(|()| (self.job.fetch)(&repo, &git_ref));
            if let Err(err) = fetched.and_then(|tarball| jail.unpack(&tarball, &host, true)) {
                let _ = std::fs::remove_dir_all(&host);
                self.log(&format!(
                    "##[error]Could not download {repo}@{git_ref}: {err:#}"
                ));
                return None;
            }
        }
        Some(if sub.is_empty() {
            (host, format!("{}/{dir}", inside.actions))
        } else {
            (host.join(&sub), format!("{}/{dir}/{sub}", inside.actions))
        })
    }

    /// The action's `action.yml` (or `.yaml`), read as JSON.
    pub(super) fn manifest(&mut self, host_dir: &Path, uses: &str) -> Option<Value> {
        let Some(manifest) = ["action.yml", "action.yaml"]
            .iter()
            .map(|file| host_dir.join(file))
            .find(|path| path.is_file())
        else {
            self.log(&format!("##[error]{uses} has no action.yml."));
            return None;
        };
        let read = self
            .job
            .dirs
            .beneath()
            .read_to_string(&manifest)
            .map_err(|err| err.to_string())
            .and_then(|yaml| {
                serde_yaml::from_str::<serde_yaml::Value>(&yaml).map_err(|err| err.to_string())
            });
        match read {
            Ok(yaml) => Some(yaml_to_json(&yaml)),
            Err(err) => {
                self.log(&format!("##[error]{}: {err}", manifest.display()));
                None
            }
        }
    }
}
