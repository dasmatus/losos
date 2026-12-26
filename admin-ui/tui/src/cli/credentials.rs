//! `losos credentials`: the box's own secrets, by name.

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum CredentialsCommand {
    List,
    Rotate {
        #[arg(value_name = "NAME")]
        name: String,
    },
}
