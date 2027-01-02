//! Getting the repository: from the medium's bundle, or with a clone.

use super::run_live;
use crate::install_console::Console;
use anyhow::Context;
use losos_installer_core::clone::{Bundle, CloneJob};
use std::path::Path;

impl Console {
    /// Put the repository the plan's `git clone` names into its directory. A
    /// medium that carries it as a bundle needs neither Git nor a network.
    pub(crate) fn fetch_flake(&mut self, argv: &[String]) -> anyhow::Result<()> {
        let job = CloneJob::parse(argv).map_err(anyhow::Error::msg)?;
        let Some(bundle) = Bundle::of(job.url()) else {
            return self.clone_flake(argv);
        };
        let work = Path::new(job.work());
        if work.exists() {
            std::fs::remove_dir_all(work)
                .with_context(|| format!("clearing {}", work.display()))?;
        }
        self.set_activity(Some("Copying the repository from this medium"));
        let copied = run_live("speedrun", &bundle.args(job.work()));
        self.set_activity(None);
        copied
    }
}
