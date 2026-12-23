//! One HTTP call to a daemon over its Unix socket.

use super::Daemon;
use anyhow::bail;
use serde_json::Value;
use std::time::Duration;

impl Daemon {
    /// One call: the status and the body as it came.
    pub(crate) fn raw(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> anyhow::Result<(u16, Vec<u8>)> {
        let sent = body.map_or_default(Value::to_string);
        let kind = body.map(|_| "application/json");
        crate::ci::net::unix_http(
            &self.socket,
            method,
            path,
            kind,
            sent.as_bytes(),
            1 << 20,
            Duration::from_secs(120),
        )
    }

    /// One call: the status, and the body read as JSON (null when empty).
    pub(crate) fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> anyhow::Result<(u16, Value)> {
        let (status, raw) = self.raw(method, path, body)?;
        let answer = if raw.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&raw)
                .unwrap_or(Value::String(String::from_utf8_lossy(&raw).into()))
        };
        Ok((status, answer))
    }

    /// A call that must answer 200; anything else is the daemon's message.
    pub(crate) fn expect_ok(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> anyhow::Result<Value> {
        let (status, answer) = self.call(method, path, body)?;
        if status != 200 {
            let said = answer["message"]
                .as_str()
                .map_or_else(|| answer.to_string(), str::to_string);
            bail!("{method} {path}: {status}: {said}");
        }
        Ok(answer)
    }
}
