//! The `speedrun mirror` and `speedrun serve` commands, the server
//! side a Repos box runs.

use std::path::PathBuf;

use clap::Subcommand;

use crate::error::Result;
use crate::http::Server;
use crate::mirror::Mirror;

#[derive(Subcommand)]
pub(crate) enum MirrorCmd {
    /// Create an empty bare store.
    Init { store: PathBuf },
    /// Bring the store's refs and objects in line with a git
    /// repository (only what is new is read).
    Import {
        #[arg(long)]
        store: PathBuf,
        git_dir: PathBuf,
    },
    /// Bring a git repository in line with the store, creating it
    /// bare if it does not exist.
    Export {
        #[arg(long)]
        store: PathBuf,
        git_dir: PathBuf,
    },
}

#[derive(Subcommand)]
pub(crate) enum ServeCmd {
    /// List the store's workspaces and their heads.
    Refs {
        #[arg(long)]
        store: PathBuf,
        /// The git repository the store mirrors: taken in first, so a
        /// git push a moment ago is seen.
        #[arg(long)]
        git_dir: Option<PathBuf>,
    },
    /// Send what the "want" lines reach and the "have" lines do not.
    Upload {
        #[arg(long)]
        store: PathBuf,
        /// As for `refs`.
        #[arg(long)]
        git_dir: Option<PathBuf>,
    },
    /// Take a pack and move workspaces, fast-forward only.
    Receive {
        #[arg(long)]
        store: PathBuf,
        /// The git repository the store mirrors: brought in line before
        /// the answer is written.
        #[arg(long)]
        git_dir: Option<PathBuf>,
    },
}

impl MirrorCmd {
    pub(crate) fn run(self) -> Result<()> {
        match self {
            MirrorCmd::Init { store } => {
                Mirror::new(&store).init()?;
                out!("initialised store {}", store.display());
            }
            MirrorCmd::Import { store, git_dir } => {
                Mirror::new(&store).import(&git_dir)?.tell("import");
            }
            MirrorCmd::Export { store, git_dir } => {
                Mirror::new(&store).export(&git_dir)?.tell("export");
            }
        }
        Ok(())
    }
}

impl ServeCmd {
    pub(crate) fn run(self) -> Result<()> {
        match self {
            ServeCmd::Refs { store, git_dir } => Server::new(&store, git_dir.as_deref()).refs(),
            ServeCmd::Upload { store, git_dir } => Server::new(&store, git_dir.as_deref()).upload(),
            ServeCmd::Receive { store, git_dir } => {
                Server::new(&store, git_dir.as_deref()).receive()
            }
        }
    }
}
