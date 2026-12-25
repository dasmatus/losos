//! One disk image on its way to the edge: the bytes go into curl's standard
//! input, the ticket into a config file only root can read.

use super::Answer;
use anyhow::Context;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};

/// A curl config file holding the upload URL, removed when dropped.
struct CurlConfig(PathBuf);

impl CurlConfig {
    fn write(url: &str) -> anyhow::Result<Self> {
        let path = std::env::temp_dir().join(format!(
            "losos-vm-upload-{}.curlrc",
            crate::cloud::util::random_token(24)
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .with_context(|| format!("creating {}", path.display()))?;
        let config = Self(path);
        writeln!(file, "url = \"{url}\"").context("writing the curl config")?;
        Ok(config)
    }
}

impl Drop for CurlConfig {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// An upload under way. Dropped before [`EdgePipe::finish`], it kills curl
/// with the pipe still open, so the edge sees a broken transfer and never a
/// short file that looks whole.
pub(crate) struct EdgePipe {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    _config: Option<CurlConfig>,
}

impl EdgePipe {
    /// Whether `path` is exactly the upload route and a ticket of 64 hex
    /// characters, so nothing else is ever written into the curl config.
    #[must_use]
    pub(crate) fn is_upload_path(path: &str) -> bool {
        path.strip_prefix("/market/vm-images/upload/")
            .is_some_and(|ticket| {
                ticket.len() == 64 && ticket.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
    }

    /// Start an upload to `<registrar_url><upload_path>`, which goes only to
    /// the holder of `tls_key`: the edge that proved itself.
    pub(crate) fn open(
        registrar_url: &str,
        upload_path: &str,
        tls_key: &str,
    ) -> anyhow::Result<Self> {
        if !Self::is_upload_path(upload_path) {
            anyhow::bail!("the edge named an upload path that is not one");
        }
        let config = CurlConfig::write(&format!("{registrar_url}{upload_path}"))?;
        let mut curl = Command::new("curl");
        curl.args(["--silent", "--show-error"])
            .args(["--proto", "=https", "--proto-redir", "=https"])
            .args(["--max-redirs", "0"])
            .args(["--pinnedpubkey", &format!("sha256//{tls_key}")])
            // A transfer that moves nothing for two minutes is dead.
            .args(["--speed-limit", "1", "--speed-time", "120"])
            // The edge's answer is one small JSON object or a sentence.
            .args(["--max-filesize", "65536"])
            .args(["--header", "Content-Type: application/octet-stream"])
            .args(["--header", "Expect:"])
            .args(["--write-out", "\n%{http_code}"])
            .arg("--config")
            .arg(&config.0)
            .args(["--upload-file", "-"]);
        Self::start(&mut curl, Some(config))
            .context("running curl (is it on lososd's unit path? see modules/daemon.nix)")
    }

    /// Start `command`, which takes the image on its standard input and
    /// prints the answer's body, a line break and the status.
    fn start(command: &mut Command, config: Option<CurlConfig>) -> anyhow::Result<Self> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let stdin = child.stdin.take();
        Ok(Self {
            child: Some(child),
            stdin,
            _config: config,
        })
    }

    /// A stand-in for curl, for the tests.
    #[cfg(test)]
    pub(super) fn of_script(script: &str) -> anyhow::Result<Self> {
        Self::start(Command::new("sh").args(["-c", script]), None)
    }

    /// Send some of the image. Blocks while the edge is slow. An error means
    /// curl has gone, and [`EdgePipe::finish`] knows why.
    pub(crate) fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        match self.stdin.as_mut() {
            Some(stdin) => stdin.write_all(bytes),
            None => Err(std::io::ErrorKind::BrokenPipe.into()),
        }
    }

    /// Everything is sent: the edge's answer, a refusal included.
    pub(crate) fn finish(mut self) -> anyhow::Result<Answer> {
        drop(self.stdin.take());
        let child = self.child.take().context("the upload was over already")?;
        let out = child.wait_with_output().context("waiting for curl")?;
        if !out.status.success() {
            anyhow::bail!(
                "the upload to the edge failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        let text = String::from_utf8(out.stdout).context("the edge answered non-UTF-8")?;
        let (body, code) = text
            .rsplit_once('\n')
            .context("curl returned no status line")?;
        Ok(Answer {
            status: code
                .trim()
                .parse()
                .context("curl returned a status that is not a number")?,
            body: body.to_string(),
        })
    }
}

impl Drop for EdgePipe {
    fn drop(&mut self) {
        // The pipe is closed after curl is dead, never before.
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_upload_route_with_a_ticket_is_written_into_the_config() {
        let ticket = "ab".repeat(32);
        let good = format!("/market/vm-images/upload/{ticket}");
        assert!(EdgePipe::is_upload_path(&good));
        assert!(!EdgePipe::is_upload_path("/market/vm-images/upload/short"));
        assert!(!EdgePipe::is_upload_path(&format!(
            "{good}\"\nurl = \"https://elsewhere"
        )));
        assert!(!EdgePipe::is_upload_path(&format!(
            "/market/orders/{ticket}"
        )));
    }
}
