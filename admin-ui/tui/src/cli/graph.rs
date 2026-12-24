//! `losos graph`: one question to a box's GraphQL API.

use clap::Args;

#[derive(Debug, Args)]
pub struct GraphArgs {
    #[arg(value_name = "DOCUMENT")]
    pub document: String,
    #[arg(value_name = "JSON")]
    pub variables: Option<String>,
}
