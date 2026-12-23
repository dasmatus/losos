//! `losos edge`: the edge gateway's own commands.

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum EdgeCommand {
    Secret {
        #[command(subcommand)]
        command: SecretCommand,
    },
    Reconcile,
    Escrow {
        #[command(subcommand)]
        command: EscrowCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum SecretCommand {
    List,
    Set {
        #[arg(value_name = "NAME")]
        name: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum EscrowCommand {
    Releaser {
        #[arg(long = "new", conflicts_with = "replace")]
        make: bool,
        #[arg(long)]
        replace: bool,
    },
}
