//! The commands that set this computer up for a box's own apps.

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum CloudCommand {
    Setup {
        #[arg(long, value_name = "NAME")]
        device: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum ReposCommand {
    Setup {
        #[arg(long, value_name = "NAME")]
        device: Option<String>,
    },
    /// git's credential helper protocol, for the helper `git setup` names.
    #[command(hide = true)]
    Credential {
        #[arg(value_name = "ACTION")]
        action: String,
    },
}
