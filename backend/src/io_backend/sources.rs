//! The Compose files people write, on the box's disk. They can carry
//! passwords, so every file is root's alone.

use super::{apps_dir, atomic_write, atomic_write_secret, Confined, IoLosos};
use crate::apps::Phase;
use crate::compose::{AppSource, ComposeSources, Edition, SourceOf, StackPlace, Tree};
use anyhow::Context;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

impl IoLosos {
    /// The folder that holds the texts of `of`.
    fn source_home(&self, of: SourceOf<'_>) -> PathBuf {
        match of {
            SourceOf::App(release) => apps_dir().join(release),
            SourceOf::Service(id) => self.paths.store_dir().join("sources").join(id),
        }
    }

    /// The folder of one edition: `compose.yaml`, and `files` beside it.
    fn edition_dir(&self, of: SourceOf<'_>, edition: Edition) -> Option<PathBuf> {
        match (edition, of) {
            (Edition::Saved, _) => Some(self.source_home(of).join("source")),
            (Edition::Worked, _) => Some(self.source_home(of).join("source.worked")),
            (Edition::Stores, SourceOf::App(_)) => None,
            // Written by losos-store-sync (modules/store/service-stack.nix).
            (Edition::Stores, SourceOf::Service(id)) => {
                let held = PathBuf::from(StackPlace::service(id).held());
                Some(held.with_file_name("stores"))
            }
        }
    }

    fn deploy_file(&self, id: &str) -> PathBuf {
        self.paths
            .store_dir()
            .join("deploys")
            .join(format!("{id}.json"))
    }

    /// Write `source` into the new folder `staged`.
    fn stage(staged: &Path, source: &AppSource) -> anyhow::Result<()> {
        if staged.exists() {
            std::fs::remove_dir_all(staged).context("clearing a staged source")?;
        }
        std::fs::create_dir_all(staged).context("creating the app's directory")?;
        atomic_write_secret(&staged.join("compose.yaml"), source.compose().as_bytes())?;
        if source.files().is_empty() {
            return Ok(());
        }
        let files = Confined::join_under(staged, Path::new("files"))?;
        std::fs::create_dir_all(&files).context("creating the app's files directory")?;
        source.files().iter().try_for_each(|(path, text)| {
            atomic_write_secret(
                &Confined::join_under(&files, Path::new(path))?,
                text.as_bytes(),
            )
        })
    }
}

impl ComposeSources for IoLosos {
    fn load_source(
        &mut self,
        of: SourceOf<'_>,
        edition: Edition,
    ) -> anyhow::Result<Option<AppSource>> {
        let Some(dir) = self.edition_dir(of, edition) else {
            return Ok(None);
        };
        let compose = match std::fs::read_to_string(dir.join("compose.yaml")) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).context("reading a Compose file"),
        };
        let files = dir.join("files");
        let mut all = Vec::new();
        for path in Tree::walk(&files).context("listing the files beside a Compose file")? {
            let bytes = std::fs::read(files.join(&path)).context("reading a file of an app")?;
            all.push((path, String::from_utf8_lossy(&bytes).into_owned()));
        }
        Ok(Some(AppSource::new(compose, all)))
    }

    fn save_source(
        &mut self,
        of: SourceOf<'_>,
        source: &AppSource,
        worked: bool,
    ) -> anyhow::Result<()> {
        // Staged under a temporary name and swapped in whole, so a job never
        // reads half of one install and half of the next.
        let home = self.source_home(of);
        let staged = home.join("source.new");
        Self::stage(&staged, source)?;
        let live = home.join("source");
        if live.exists() {
            let kept = home.join("source.worked");
            let gone = if worked { &kept } else { &live };
            if gone.exists() {
                std::fs::remove_dir_all(gone).context("clearing an old source")?;
            }
            if worked {
                std::fs::rename(&live, &kept).context("keeping the source that works")?;
            }
        }
        std::fs::rename(&staged, &live).context("putting the source in place")
    }

    fn drop_source(&mut self, of: SourceOf<'_>) -> anyhow::Result<()> {
        for name in ["source", "source.worked", "source.new"] {
            let dir = self.source_home(of).join(name);
            if dir.exists() {
                std::fs::remove_dir_all(dir).context("removing a saved source")?;
            }
        }
        Ok(())
    }

    fn service_phase(&mut self, id: &str) -> Phase {
        std::fs::read(self.deploy_file(id))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|doc| serde_json::from_value(doc["phase"].clone()).ok())
            .unwrap_or(Phase::Installing)
    }

    fn service_asked(&mut self, id: &str) -> anyhow::Result<()> {
        let asked = json!({ "phase": Phase::Installing, "message": null });
        atomic_write(&self.deploy_file(id), format!("{asked}\n").as_bytes())
    }
}
