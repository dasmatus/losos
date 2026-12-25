//! One JSON POST through curl. The body goes to curl on stdin, never as an
//! argument any process on the box could read in `/proc`, and the answer is
//! read up to a size its caller names.

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};

use serde_json::Value;

/// The request, before it is sent.
pub(super) struct PostJson {
    curl: Command,
    body: Vec<u8>,
}

impl PostJson {
    /// `body` for `url`, given up after `most_secs`.
    pub(super) fn new(url: &str, body: &Value, most_secs: u64) -> Self {
        let mut curl = Command::new("curl");
        curl.args(["-fsS", "--max-time", &most_secs.to_string()])
            .args(["-X", "POST", "-H", "Content-Type: application/json"])
            .args(["--data-binary", "@-", url]);
        PostJson {
            curl,
            body: body.to_string().into_bytes(),
        }
    }

    /// curl itself, for the options only one caller needs.
    pub(super) fn curl(&mut self) -> &mut Command {
        &mut self.curl
    }

    /// Start curl and hand it the body. curl reads all of it before it
    /// connects, so this cannot block on a full pipe the other way.
    pub(super) fn start(&mut self) -> Result<Child, String> {
        self.curl
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = self.curl.spawn().map_err(|e| e.to_string())?;
        let taken = child
            .stdin
            .take()
            .map_or(Ok(()), |mut stdin| stdin.write_all(&self.body));
        if let Err(why) = taken {
            Self::stop(&mut child);
            return Err(format!("it did not take the request: {why}"));
        }
        Ok(child)
    }

    /// Send it and read the answer, refusing one of more than `most` bytes.
    pub(super) fn answer(&mut self, most: usize) -> Result<Vec<u8>, String> {
        let mut child = self.start()?;
        let mut answer = Vec::new();
        let room = u64::try_from(most).unwrap_or(u64::MAX).saturating_add(1);
        let read = child
            .stdout
            .take()
            .map_or(Ok(0), |out| out.take(room).read_to_end(&mut answer));
        if read.is_err() || answer.len() > most {
            Self::stop(&mut child);
            return Err(read.map_or_else(|e| e.to_string(), |_| "the answer is too long".into()));
        }
        Self::finished(child).map(|()| answer)
    }

    /// Wait for curl; what it said when it failed.
    pub(super) fn finished(mut child: Child) -> Result<(), String> {
        let mut said = String::new();
        if let Some(stderr) = child.stderr.take() {
            let _ = stderr.take(4096).read_to_string(&mut said);
        }
        let status = child.wait().map_err(|e| e.to_string())?;
        if status.success() {
            return Ok(());
        }
        let said: String = said.trim().chars().take(160).collect();
        Err(format!("{status}: {said}"))
    }

    /// End curl and collect it, so that no zombie is left.
    pub(super) fn stop(child: &mut Child) {
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[cfg(test)]
pub(super) mod fake_http;

#[cfg(test)]
pub(super) mod tests;
