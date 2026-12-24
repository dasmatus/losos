//! The imports as `losos-login` subcommands, each run once by a unit of its
//! own before LosOS Login starts.

use super::files::ImportFiles;
use super::old_files::OldFiles;
use crate::signon::http::Asked;
use clap::Subcommand;
use std::path::PathBuf;

/// Which older store to carry second factors over from.
#[derive(Subcommand)]
pub enum Command {
    /// Carry authenticator apps and passkeys over from Authelia, once.
    /// Authelia's database is only read; a second run changes nothing.
    ImportAuthelia {
        /// Authelia's SQLite database.
        #[arg(long)]
        authelia_db: PathBuf,
        /// The file holding Authelia's storage encryption key.
        #[arg(long)]
        authelia_key: PathBuf,
        /// LosOS Login's session file, where second factors are kept.
        #[arg(long, required_unless_present = "rqlite")]
        sessions: Option<PathBuf>,
        /// An rqlite URL to import into instead of `--sessions`.
        #[arg(long)]
        rqlite: Option<String>,
        /// LosOS Login's key for authenticator app secrets (made if missing).
        #[arg(long)]
        factor_key: PathBuf,
        /// Where the JSON report of what was carried goes.
        #[arg(long)]
        report: PathBuf,
    },
    /// Carry second factors from the session file an older build kept into
    /// rqlite. The file is only read, and a factor rqlite has stays.
    ImportSessions {
        /// The people file lososd writes: only they are carried.
        #[arg(long)]
        people: PathBuf,
        /// The session file the older build kept.
        #[arg(long)]
        sessions: PathBuf,
        /// The rqlite URL second factors are kept at now.
        #[arg(long)]
        rqlite: String,
        /// The key authenticator app secrets are sealed with.
        #[arg(long)]
        factor_key: PathBuf,
    },
}

impl Command {
    /// Do what was asked and log the counts.
    ///
    /// # Errors
    /// When a file or a store cannot be read or written.
    pub fn run(self) -> anyhow::Result<()> {
        match self {
            Command::ImportAuthelia {
                authelia_db,
                authelia_key,
                sessions,
                rqlite,
                factor_key,
                report,
            } => Self::import_authelia(&ImportFiles {
                authelia_db,
                authelia_key,
                sessions,
                rqlite,
                factor_key,
                report,
            }),
            Command::ImportSessions {
                people,
                sessions,
                rqlite,
                factor_key,
            } => Self::import_sessions(&OldFiles {
                people,
                sessions,
                rqlite,
                factor_key,
            }),
        }
    }

    fn import_authelia(files: &ImportFiles) -> anyhow::Result<()> {
        let done = files.run(Asked::now())?;
        tracing::info!(
            apps = done.apps.carried,
            passkeys = done.passkeys.carried,
            skipped = done.skipped.len(),
            "second factors carried over from Authelia"
        );
        Ok(())
    }

    fn import_sessions(files: &OldFiles) -> anyhow::Result<()> {
        let done = files.run()?;
        if done.unreadable > 0 {
            tracing::warn!(
                apps = done.unreadable,
                "left behind: this box's key does not open these authenticator apps"
            );
        }
        tracing::info!(
            apps = done.apps.carried,
            passkeys = done.passkeys.carried,
            kept = done.apps.present + done.passkeys.present,
            "second factors carried over from the old session file"
        );
        Ok(())
    }
}
