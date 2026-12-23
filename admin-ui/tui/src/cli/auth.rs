//! `losos auth`: signing in and out, who is signed in, and the token a
//! program beside this one (the `LosOS` app) is handed.

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum AuthCommand {
    Login {
        #[arg(value_name = "URL")]
        url: Option<String>,
        #[arg(long, value_name = "FINGERPRINT")]
        key: Option<String>,
        #[arg(long, value_name = "FPR")]
        fingerprint: Option<String>,
    },
    Logout {
        #[arg(value_name = "URL")]
        url: Option<String>,
    },
    Status,
    Token,
}
