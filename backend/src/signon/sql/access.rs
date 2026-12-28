//! What it takes to open an rqlite node: its address, the password and
//! the certificate to trust (`modules/login-rqlite-client.nix`).

use anyhow::{bail, Context};
use base64::Engine;
use std::path::PathBuf;

/// An rqlite node, and the files that open it. Both are read again for
/// each connection, because rqlite makes its certificate as it starts.
#[derive(Debug, Clone, clap::Args, losos_fields::Fields)]
#[fields(get, edit(url), with(url), build)]
pub struct RqliteAt {
    /// The `https://` URL of the rqlite node everything is kept in.
    // Clap would ask for the three on every start, given or not, so each
    // asks only for the others.
    #[arg(
        long = "rqlite",
        id = "rqlite",
        value_name = "URL",
        required = false,
        requires_all = ["password_file", "certificate"]
    )]
    url: String,
    /// The file holding rqlite's password.
    #[arg(
        long = "rqlite-password-file",
        value_name = "FILE",
        required = false,
        requires = "rqlite"
    )]
    password_file: PathBuf,
    /// The one certificate (PEM) rqlite may answer with.
    #[arg(
        long = "rqlite-cert",
        value_name = "FILE",
        required = false,
        requires = "rqlite"
    )]
    certificate: PathBuf,
}

impl RqliteAt {
    /// The node `$LOSOS_LOGIN_RQLITE_URL` names, if any, opened with
    /// `$LOSOS_LOGIN_RQLITE_PASSWORD_FILE` and `$LOSOS_LOGIN_RQLITE_CERT`.
    ///
    /// # Errors
    /// When the URL is set and one of the two files is not.
    pub fn from_env() -> anyhow::Result<Option<RqliteAt>> {
        let Some(url) = Self::variable("LOSOS_LOGIN_RQLITE_URL") else {
            return Ok(None);
        };
        let file = |name: &str| {
            Self::variable(name)
                .map(PathBuf::from)
                .with_context(|| format!("{name} is not set"))
        };
        Ok(Some(RqliteAt {
            url,
            password_file: file("LOSOS_LOGIN_RQLITE_PASSWORD_FILE")?,
            certificate: file("LOSOS_LOGIN_RQLITE_CERT")?,
        }))
    }

    fn variable(name: &str) -> Option<String> {
        std::env::var(name).ok().filter(|value| !value.is_empty())
    }

    /// The value of the `Authorization` header.
    pub(super) fn authorization(&self) -> anyhow::Result<String> {
        let password = std::fs::read_to_string(&self.password_file)
            .with_context(|| format!("reading {}", self.password_file.display()))?;
        let password = password.trim();
        if password.is_empty() {
            bail!("{} is empty", self.password_file.display());
        }
        let pair = base64::engine::general_purpose::STANDARD.encode(format!("losos:{password}"));
        Ok(format!("Basic {pair}"))
    }
}
