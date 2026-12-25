//! `losos graph`: one question to a box's GraphQL API.

use clap::Args;

#[derive(Debug, Args, losos_fields::Fields)]
#[fields(get)]
pub struct GraphArgs {
    #[arg(value_name = "DOCUMENT")]
    document: String,
    #[arg(value_name = "JSON")]
    variables: Option<String>,
}
