//! `losos agents`: the companion in the AI tools on this computer.

use clap::Subcommand;

use super::GraphArgs;

#[derive(Debug, Subcommand)]
pub enum AgentsCommand {
    List,
    Install {
        #[arg(value_name = "TOOL")]
        tools: Vec<String>,
        #[arg(short, long)]
        yes: bool,
    },
    Remove {
        #[arg(value_name = "TOOL")]
        tools: Vec<String>,
        #[arg(short, long)]
        yes: bool,
    },
    /// One line for the installer: the AI tools found, when the companion
    /// is in none of them yet.
    #[command(hide = true)]
    Hint,
    /// One question as the companion asks it, to see what it can reach.
    #[command(hide = true)]
    Call(GraphArgs),
}
