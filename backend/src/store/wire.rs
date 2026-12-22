//! How the store reaches the internet: one bounded HTTPS GET at a time, and
//! only to the few hosts a catalogue lives on.

use std::process::Command;

use super::Invalid;

/// One bounded GET. The box uses [`Curl`]; tests hand back recorded bodies.
pub trait Wire {
    /// # Errors
    /// When the address cannot be reached or answers too much.
    fn get(&mut self, url: &str, max_bytes: usize, timeout_secs: u32) -> Result<String, String>;
}

/// An address the store may read. Loopback, a private address, a bare IP and
/// a userinfo trick all fail the host comparison before curl runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogueUrl;

impl CatalogueUrl {
    /// The hosts the catalogues live on, all of them https.
    #[must_use]
    pub fn hosts() -> [&'static str; 3] {
        [
            "hub.docker.com",
            "api.github.com",
            "raw.githubusercontent.com",
        ]
    }

    /// # Errors
    /// When the address is not one the store may fetch.
    pub fn check(url: &str) -> Result<(), Invalid> {
        let parsed = url::Url::parse(url).map_err(|_| Invalid("not a catalog URL".into()))?;
        if parsed.scheme() != "https"
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.port().is_some()
            || parsed.fragment().is_some()
            || !Self::hosts().contains(&parsed.host_str().unwrap_or(""))
            || url.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(Invalid("not an allowed catalog URL".into()));
        }
        Ok(())
    }
}

/// The box's own wire: one `curl` a call. Nothing goes through a shell, no
/// `--insecure`, and a redirect may not leave HTTPS. `curl` must be on
/// lososd's unit `path` (modules/daemon.nix), which replaces PATH.
#[derive(Debug, Clone, Copy, Default)]
pub struct Curl;

impl Curl {
    fn command(url: &str, max_bytes: usize, timeout_secs: u32) -> Command {
        let mut curl = Command::new("curl");
        curl.args(["--silent", "--show-error", "--fail", "--location"])
            .args(["--proto", "=https", "--proto-redir", "=https"])
            .args(["--max-time", &timeout_secs.to_string()])
            .args(["--max-filesize", &max_bytes.to_string()])
            .args(["--header", "Accept: application/json"])
            .arg(url);
        curl
    }
}

impl Wire for Curl {
    fn get(&mut self, url: &str, max_bytes: usize, timeout_secs: u32) -> Result<String, String> {
        CatalogueUrl::check(url).map_err(|e| e.to_string())?;
        let out = Self::command(url, max_bytes, timeout_secs)
            .output()
            .map_err(|e| format!("running curl (is it on lososd's unit path?): {e}"))?;
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr);
            return Err(format!("the fetch failed: {}", why.trim()));
        }
        // --max-filesize only acts on a declared Content-Length, so a
        // chunked response can still overrun it.
        if out.stdout.len() > max_bytes {
            return Err(format!("the answer was more than {max_bytes} bytes"));
        }
        String::from_utf8(out.stdout).map_err(|_| "the answer is not UTF-8".into())
    }
}
