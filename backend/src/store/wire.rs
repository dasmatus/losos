//! How the store reaches the internet: one bounded HTTPS GET at a time, and
//! only to the hosts [`CatalogueUrl`] names.

use std::process::Command;

use super::{CatalogueUrl, Wire};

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
        CatalogueUrl::check(url).map_err(|error| error.to_string())?;
        let out = Self::command(url, max_bytes, timeout_secs)
            .output()
            .map_err(|error| format!("running curl (is it on lososd's unit path?): {error}"))?;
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
