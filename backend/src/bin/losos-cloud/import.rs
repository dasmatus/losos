//! `losos-cloud import`: everything out of a Nextcloud, once.

use losos_ctl::cloud::{self, Cloud, Config};
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub(crate) struct ImportArgs {
    #[arg(long)]
    from: PathBuf,
    #[arg(long)]
    dump: Option<PathBuf>,
    /// Nextcloud's `config.php`, whose secret keeps its app passwords
    /// working.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Write what came across, per person, as JSON here.
    #[arg(long)]
    report: Option<PathBuf>,
}

impl ImportArgs {
    /// The database first: should it fail, the files are still where
    /// Nextcloud kept them and the next run starts over.
    pub(crate) fn run(self, root: &Path) -> anyhow::Result<()> {
        let cloud = Cloud::open(root, Config::default())?;
        let mut moved = match &self.dump {
            Some(dump) => cloud::import::database(&cloud, dump)?,
            None => cloud::import::Report::default(),
        };
        if let (Some(dump), Some(config)) = (&self.dump, &self.config) {
            for (login, n) in cloud::import::passwords(&cloud, dump, config)? {
                moved.people.entry(login).or_default().app_passwords += n;
            }
        }
        if let Some(dump) = &self.dump {
            for (login, n) in cloud::import::trash(&cloud, &self.from, dump)? {
                moved.people.entry(login).or_default().trash += n;
            }
        }
        for (login, n) in cloud::import::nextcloud(&cloud, &self.from)? {
            moved.people.entry(login).or_default().files += n;
        }
        cloud::import::write_notes(&cloud, &moved)?;
        for (login, person) in &moved.people {
            println!(
                "{login}: {} files, {} in the trash, {} calendars ({} events, {} tasks), {} address books ({} contacts), {} boards ({} cards), {} app passwords, {} not moved",
                person.files, person.trash, person.calendars, person.events, person.tasks, person.address_books, person.contacts, person.boards, person.cards, person.app_passwords, person.not_moved.len()
            );
        }
        if let Some(path) = self.report {
            std::fs::write(path, serde_json::to_vec_pretty(&moved)?)?;
        }
        Ok(())
    }
}
