//! A stdio MCP server, one session per exchange.

use super::{McpEntry, Transport, IO_TIMEOUT_MS, MAX_LINE_BYTES, MAX_RESPONSE_BYTES};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

/// A stdio MCP session: the child, its stdin and a reader that turns the
/// child's JSON lines into values. The reader stops at a size cap, and a
/// request waits at most [`IO_TIMEOUT_MS`].
pub(super) struct StdioSession {
    child: Child,
    input: ChildStdin,
    answers: Receiver<Value>,
}

impl StdioSession {
    pub(super) fn open(entry: &McpEntry) -> Result<Self, String> {
        entry.checked()?;
        let Transport::Stdio { command, args } = &entry.transport else {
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
            .map_err(|e| format!("the MCP {} did not start: {e}", entry.slug))?;
        let input = child
            .stdin
            .take()
            .ok_or_else(|| "no MCP stdin".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "no MCP stdout".to_string())?;
        let (send, answers) = mpsc::channel();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut seen = 0usize;
            loop {
                let mut line = Vec::new();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                if line.len() > MAX_LINE_BYTES || seen + line.len() > MAX_RESPONSE_BYTES {
                    break;
                }
                seen += line.len();
                if let Ok(value) = serde_json::from_slice::<Value>(&line) {
                    if send.send(value).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(StdioSession {
            child,
            input,
            answers,
        })
    }

    pub(super) fn request(&mut self, message: &Value) -> Result<Value, String> {
        let mut line = serde_json::to_vec(message).map_err(|e| format!("the MCP call: {e}"))?;
        line.push(b'\n');
        self.input
            .write_all(&line)
            .and_then(|()| self.input.flush())
            .map_err(|e| format!("the MCP did not read the call: {e}"))?;
        let wanted = message.get("id").cloned();
        loop {
            let answer = self
                .answers
                .recv_timeout(Duration::from_millis(IO_TIMEOUT_MS))
                .map_err(|_| "the MCP did not answer".to_string())?;
            // Notifications and another request's answer are not ours.
            if answer.get("id").is_some() && answer.get("id") == wanted.as_ref() {
                return answer.get("result").cloned().ok_or_else(|| {
                    answer.get("error").map_or_else(
                        || "the MCP answered nothing".into(),
                        |e| format!("the MCP refused the call: {e}"),
                    )
                });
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
