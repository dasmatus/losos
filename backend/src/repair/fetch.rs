//! One request to a registry, as anyone could make it.

use std::process::Command;

use losos_repair_core::{Ask, Reply};

/// `curl`, over https alone, with no account and no settings of its own.
pub(super) struct Fetch;

impl Fetch {
    pub(super) fn run(ask: &Ask) -> (Reply, String) {
        match Self::command(ask).output() {
            Ok(out) => Self::read(&out.stderr, &out.stdout),
            Err(error) => {
                tracing::warn!(%error, "curl did not start");
                (Reply::default(), String::new())
            }
        }
    }

    fn command(ask: &Ask) -> Command {
        let mut curl = Command::new("curl");
        curl.args(["--disable", "--silent", "--location", "--max-redirs", "3"])
            .args(["--proto", "=https", "--proto-redir", "=https"])
            .args(["--max-time", "20", "--max-filesize", "1000000"])
            .args([
                "--write-out",
                "%{stderr}%{http_code} %header{www-authenticate}",
            ]);
        if let Some(token) = ask.token() {
            curl.args(["--header", &format!("Authorization: Bearer {token}")]);
        }
        curl.arg(ask.url());
        curl
    }

    /// The status and the challenge came on stderr, the body on stdout.
    pub(super) fn read(said: &[u8], body: &[u8]) -> (Reply, String) {
        let said = String::from_utf8_lossy(said);
        let (status, challenge) = said.trim().split_once(' ').unwrap_or((said.trim(), ""));
        let reply = Reply::new(status.parse().unwrap_or(0), challenge.trim().to_string());
        (reply, String::from_utf8_lossy(body).into_owned())
    }
}
