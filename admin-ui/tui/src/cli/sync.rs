//! `losos sync`: the folder kept the same as `LosOS` Cloud.

use std::path::PathBuf;

use clap::{Args, Subcommand, ValueEnum};

#[derive(Debug, Args, losos_fields::Fields)]
#[fields(get)]
#[command(args_conflicts_with_subcommands = true)]
pub struct SyncArgs {
    #[command(subcommand)]
    command: Option<SyncCommand>,
    #[arg(long, value_name = "DIR")]
    folder: Option<PathBuf>,
    #[arg(long)]
    watch: bool,
    #[arg(long)]
    fresh: bool,
}

#[derive(Debug, Subcommand)]
pub enum SyncCommand {
    Background {
        #[arg(value_name = "on|off", hide_possible_values = true)]
        switch: Switch,
    },
    Status,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Switch {
    On,
    Off,
}
