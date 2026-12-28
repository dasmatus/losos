//! A stdio MCP server, one session per exchange.

use super::lines::JsonLines;
use super::{Dns, McpEntry, McpLimit, Transport};
use losos_ai_core::tag::mcp::Rpc;
use serde_json::Value;
use std::io::{BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

/// A stdio MCP session: the child, a thread that writes to it and one that
/// reads its [`JsonLines`]. Neither side can hold a request past its time:
/// dropping the session ends the child, and with it both threads.
pub(super) struct StdioSession {
    child: Child,
    input: Sender<Vec<u8>>,
    answers: Receiver<Value>,
}

impl StdioSession {
    pub(super) fn open(entry: &McpEntry) -> Result<Self, String> {
        entry.checked(&Dns::lookup)?;
        let Transport::Stdio { command, args } = entry.transport() else {
            return Err("this MCP is not a local command".into());
        };
        let mut call = Command::new(command);
        call.args(args)
            // A registered entry is data, not an environment: nothing in
            // lososd's credential directory reaches a server by accident.
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = call
            .spawn()
            .map_err(|e| format!("the MCP {} did not start: {e}", entry.slug()))?;
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| "no MCP stdin".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "no MCP stdout".to_string())?;
        let (input, lines) = mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            for line in lines {
                if stdin.write_all(&line).and_then(|()| stdin.flush()).is_err() {
                    break;
                }
            }
        });
        let (send, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for value in JsonLines::of(BufReader::new(stdout)) {
                if send.send(value).is_err() {
                    break;
                }
            }
        });
        Ok(StdioSession {
            child,
            input,
            answers,
        })
    }

    /// Send a message that asks for no answer.
    pub(super) fn notify(&self, message: &Value) -> Result<(), String> {
        let mut line = serde_json::to_vec(message).map_err(|e| format!("the MCP call: {e}"))?;
        line.push(b'\n');
        self.input
            .send(line)
            .map_err(|_| "the MCP did not read the call".to_string())
    }

    /// One call and its answer, at most [`McpLimit::WaitMs`] in all.
    pub(super) fn request(&self, message: &Value) -> Result<Value, String> {
        let most = u64::try_from(McpLimit::WaitMs.count()).unwrap_or(u64::MAX);
        self.request_within(message, Duration::from_millis(most))
    }

    /// The time runs from the send, whatever else the server says meanwhile.
    fn request_within(&self, message: &Value, most: Duration) -> Result<Value, String> {
        let until = Instant::now() + most;
        self.notify(message)?;
        loop {
            let answer = self
                .answers
                .recv_timeout(until.saturating_duration_since(Instant::now()))
                .map_err(|_| "the MCP did not answer".to_string())?;
            // Notifications and another request's answer are not ours.
            if Rpc::answers(&answer, message) {
                return Rpc::result(&answer, "the MCP answered nothing");
            }
            // A server that talks without a pause leaves no wait to time out.
            if Instant::now() >= until {
                return Err("the MCP did not answer".into());
            }
        }
    }
}

impl Drop for StdioSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests;
