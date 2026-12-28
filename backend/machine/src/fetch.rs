//! Getting the image: a file over https, or a container image's disk.

use std::path::Path;

use anyhow::{ensure, Context as _};
use losos_machine_core::{FetchPlan, Source};

use crate::program::Run;
use crate::tries::Tries;

/// The way to one image.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Fetch<'a> {
    source: &'a Source,
    plan: FetchPlan<'a>,
}

impl Fetch<'_> {
    /// Download the image to `Paths::fetched`. One over https goes on
    /// where the last try broke off.
    ///
    /// # Errors
    /// The place does not answer, or holds no disk.
    pub(crate) async fn run(&self) -> anyhow::Result<()> {
        let paths = self.plan.paths();
        if Path::new(&paths.fetched()).exists() {
            return Ok(());
        }
        match self.source {
            Source::Http(from) => {
                Run::output(Run::new(self.plan.curl(from)).command()).await?;
            }
            Source::Registry(from) => self.registry(from).await?,
        }
        std::fs::rename(paths.fetching(), paths.fetched()).context("keeping the download")
    }

    /// Get the disk out of a container image.
    async fn registry(&self, from: &str) -> anyhow::Result<()> {
        let paths = self.plan.paths();
        let layers = paths.layers();
        let layers = Path::new(&layers);
        Self::clear(layers)?;
        let mut command = Run::new(self.plan.layers(from)).command();
        command.env("TMPDIR", paths.volume());
        Run::output(command).await?;
        let found = self.disk_in(layers).await;
        Self::clear(layers)?;
        if !matches!(found, Ok(true)) {
            Tries::new(paths).begin()?;
        }
        ensure!(found?, "{from} has no disk image in it");
        Ok(())
    }

    /// Unpack the first `disk/` file of any layer to `Paths::fetching`.
    async fn disk_in(&self, layers: &Path) -> anyhow::Result<bool> {
        for entry in std::fs::read_dir(layers).context("reading the image's layers")? {
            let layer = entry?.path().display().to_string();
            let list = Run::new(FetchPlan::list(&layer));
            let Ok(names) = Run::output(list.command()).await else {
                continue; // the manifest, not a layer
            };
            let Some(name) = FetchPlan::disk_in(&names) else {
                continue;
            };
            let unpack = Run::new(FetchPlan::extract(&layer, &name));
            let into = self.plan.paths().fetching();
            Run::into_file(unpack.command(), into.as_ref(), self.plan.room()).await?;
            return Ok(true);
        }
        Ok(false)
    }

    fn clear(folder: &Path) -> anyhow::Result<()> {
        match std::fs::remove_dir_all(folder) {
            Err(why) if why.kind() != std::io::ErrorKind::NotFound => {
                Err(why).with_context(|| format!("clearing {}", folder.display()))
            }
            _ => Ok(()),
        }
    }
}
