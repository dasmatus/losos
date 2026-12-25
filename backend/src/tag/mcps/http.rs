//! An MCP server on a local URL, one JSON-RPC message a POST. The message
//! and the session the server named stay out of curl's arguments: the one
//! goes in on stdin, the other in a file only this user can read.

use std::io::Write;

use losos_ai_core::tag::mcp::{Rpc, SessionId};
use serde_json::Value;
use tempfile::NamedTempFile;

use super::{resolve_local, McpLimit};
use crate::tag::post_json::PostJson;

/// The headers of one exchange, as curl reads and writes them.
struct Headers {
    /// `Mcp-Session-Id: …`, or nothing before there is a session.
    sent: NamedTempFile,
    received: NamedTempFile,
}

impl Headers {
    fn with(session: Option<&str>) -> Result<Self, String> {
        let kept = |e: std::io::Error| format!("the MCP headers could not be kept: {e}");
        let mut sent = NamedTempFile::new().map_err(kept)?;
        if let Some(line) = session.and_then(SessionId::header) {
            writeln!(sent, "{line}").map_err(kept)?;
        }
        Ok(Headers {
            sent,
            received: NamedTempFile::new().map_err(kept)?,
        })
    }

    /// The session id the server answered with, if it named one.
    fn session(&self) -> Option<String> {
        let received = std::fs::read_to_string(self.received.path()).unwrap_or_default();
        SessionId::read(&received)
    }
}

/// A server at a local URL.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct HttpServer<'a>(&'a str);

impl HttpServer<'_> {
    /// The POST, its address pinned to the one that was just checked.
    fn post(&self, message: &Value, headers: &Headers) -> Result<PostJson, String> {
        let pin = resolve_local(self.0)?;
        let most_secs = u64::try_from(McpLimit::WaitMs.count() / 1000).unwrap_or(u64::MAX);
        let mut post = PostJson::new(self.0, message, most_secs);
        post.curl()
            .args(["--connect-timeout", "5"])
            .args([
                "--max-filesize",
                &McpLimit::ResponseBytes.count().to_string(),
            ])
            .args(["--resolve", &pin])
            .args(["-H", "Accept: application/json, text/event-stream"])
            .arg("-H")
            .arg(format!("@{}", headers.sent.path().display()))
            .arg("-D")
            .arg(headers.received.path());
        Ok(post)
    }

    /// The JSON-RPC answer to one POST, and the session id the server named.
    pub(super) fn request(
        &self,
        message: &Value,
        session: Option<&str>,
    ) -> Result<(Value, Option<String>), String> {
        let headers = Headers::with(session)?;
        let answer = self
            .post(message, &headers)?
            .answer(McpLimit::ResponseBytes.count())
            .map_err(|e| format!("the MCP did not answer: {e}"))?;
        let value = Rpc::matching(&String::from_utf8_lossy(&answer), message)
            .ok_or_else(|| "the MCP answer had no matching call".to_string())?;
        let result = Rpc::result(&value, "the MCP refused the call: null")?;
        Ok((result, headers.session()))
    }
}

#[cfg(test)]
mod tests;
