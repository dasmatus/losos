//! The `curl` that carries a request to an edge. It follows no redirect and
//! stops at a time and a size, so an edge cannot send the token elsewhere or
//! hold the caller.

use super::{EdgeCall, Schemes};
use anyhow::Context;
use std::io::Write;
use std::process::{Command, Output, Stdio};
use tokio::io::AsyncWriteExt;

/// One request: what curl is told, and what it is given on stdin.
pub(super) struct Sent {
    method: String,
    url: String,
    body: Option<String>,
    max_reply: usize,
}

/// An HTTP status and the body that came with it.
pub(super) type Answer = (u16, Vec<u8>);

impl Schemes {
    fn curl(self) -> &'static str {
        match self {
            Schemes::Https => "=https",
            Schemes::HttpsOrHttp => "=https,http",
        }
    }
}

impl EdgeCall<'_> {
    /// The body, which holds the token, goes to curl on stdin and never into
    /// an argument vector. There is no `--fail`: the body of a refusal is the
    /// sentence the owner reads.
    fn command(&self, sent: &Sent) -> Command {
        let schemes = self.schemes.curl();
        let mut command = Command::new(self.curl);
        command
            .args(["--silent", "--show-error", "--max-redirs", "0"])
            .args(["--proto", schemes, "--proto-redir", schemes])
            .args(["--max-time", &self.timeout_secs.to_string()])
            .args(["--max-filesize", &sent.max_reply.to_string()])
            .args(["--header", "Accept: application/json"])
            .args(["--write-out", "\n%{http_code}"])
            .args(["--request", &sent.method]);
        if let Some(pin) = self.pin {
            command.args(["--pinnedpubkey", &format!("sha256//{pin}")]);
        }
        if sent.body.is_some() {
            command
                .args(["--header", "Content-Type: application/json"])
                .args(["--data-binary", "@-"])
                .stdin(Stdio::piped());
        } else {
            command.stdin(Stdio::null());
        }
        command
            .arg(&sent.url)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    pub(super) fn send(&self, sent: &Sent) -> anyhow::Result<Answer> {
        let mut child = self
            .command(sent)
            .spawn()
            .context("running curl (is it on this service's path?)")?;
        if let (Some(body), Some(mut stdin)) = (&sent.body, child.stdin.take()) {
            stdin
                .write_all(body.as_bytes())
                .context("sending the request to curl")?;
        }
        let out = child.wait_with_output().context("waiting for curl")?;
        sent.answer(out)
    }

    pub(super) async fn send_async(&self, sent: &Sent) -> anyhow::Result<Answer> {
        let mut child = tokio::process::Command::from(self.command(sent))
            .kill_on_drop(true)
            .spawn()
            .context("running curl (is it on this service's path?)")?;
        if let (Some(body), Some(mut stdin)) = (&sent.body, child.stdin.take()) {
            stdin
                .write_all(body.as_bytes())
                .await
                .context("sending the request to curl")?;
        }
        let out = child.wait_with_output().await.context("waiting for curl")?;
        sent.answer(out)
    }
}

impl Sent {
    pub(super) fn new(method: &str, url: String, body: Option<String>, max_reply: usize) -> Sent {
        Sent {
            method: method.to_string(),
            url,
            body,
            max_reply,
        }
    }

    /// The status curl wrote after the body, and the body.
    fn answer(&self, out: Output) -> anyhow::Result<Answer> {
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!("the edge did not answer: {}", why.trim());
        }
        let mut raw = out.stdout;
        let cut = raw
            .iter()
            .rposition(|byte| *byte == b'\n')
            .context("curl gave no status")?;
        let status = std::str::from_utf8(&raw[cut + 1..])?
            .trim()
            .parse()
            .context("curl gave a status that is not a number")?;
        raw.truncate(cut);
        if raw.len() > self.max_reply {
            anyhow::bail!("the edge answered more than {} bytes", self.max_reply);
        }
        Ok((status, raw))
    }
}
