//! Finding a `uses:` action: in the workspace, or downloaded from GitHub
//! once per job, and reading its `action.yml`.

use super::Engine;
use crate::ci::runner::beneath::Kind;
use crate::ci::workflow::yaml_to_json;
use losos_ci_core::runner::reference::Reference;
use serde_json::Value;
use std::path::{Path, PathBuf};

impl Engine<'_, '_> {
    /// The action's directory on the host and inside, downloaded first
    /// when it comes from GitHub.
    pub(super) fn locate(&mut self, uses: &str) -> Option<(PathBuf, String)> {
        let reference = match Reference::parse(uses) {
            Ok(reference) => reference,
            Err(why) => {
                self.log(&format!("##[error]{why}"));
                return None;
            }
        };
        let inside = reference.inside(self.job.sandbox.inside());
        let (repo, git_ref, path) = match reference {
            Reference::Local(path) => {
                return Some((self.job.dirs.workspace().join(path), inside));
            }
            Reference::Remote {
                repo,
                git_ref,
                path,
            } => (repo, git_ref, path),
        };
        let host = self.job.dirs.actions().join(format!("{repo}/{git_ref}"));
        if !host.exists() {
            self.log(&format!("Downloading {repo}@{git_ref} from GitHub"));
            let jail = self.job.dirs.beneath();
            let made = jail.create_dir_all(&host).map_err(Into::into);
            let fetched = made.and_then(|()| (self.job.fetch)(&repo, &git_ref));
            if let Err(err) = fetched.and_then(|tarball| jail.unpack(&tarball, &host, true)) {
                let _ = jail.remove_dir_all(&host);
                self.log(&format!(
                    "##[error]Could not download {repo}@{git_ref}: {err:#}"
                ));
                return None;
            }
        }
        let host = if path.is_empty() {
            host
        } else {
            host.join(path)
        };
        Some((host, inside))
    }

    /// The action's `action.yml` (or `.yaml`), read as JSON.
    pub(super) fn manifest(&mut self, host_dir: &Path, uses: &str) -> Option<Value> {
        let jail = self.job.dirs.beneath();
        let Some(manifest) = ["action.yml", "action.yaml"]
            .iter()
            .map(|file| host_dir.join(file))
            .find(|path| jail.kind(path) == Some(Kind::File))
        else {
            self.log(&format!("##[error]{uses} has no action.yml."));
            return None;
        };
        let read = jail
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
