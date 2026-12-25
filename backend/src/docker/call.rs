//! One HTTP call to a daemon over its Unix socket.

use super::{Daemon, Request};
use losos_docker_core::Reply;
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
        crate::ci::net::Unix::unix_http(
            self.socket(),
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
        let reply = Reply::read(status, &raw);
        Ok((reply.status(), reply.body().clone()))
    }

    /// A call that must answer 200; anything else is the daemon's message.
    pub(crate) fn expect_ok(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> anyhow::Result<Value> {
        let (status, raw) = self.raw(method, path, body)?;
        Ok(Reply::read(status, &raw).ok(method, path)?)
    }

    /// The answer to `request`, whatever it is.
    pub(super) fn reply(&self, request: &Request) -> anyhow::Result<Reply> {
        let (status, raw) = self.raw(request.method(), request.path(), request.body().as_ref())?;
        Ok(Reply::read(status, &raw))
    }

    /// The body of the answer to `request`, which must be 200.
    pub(super) fn ask(&self, request: &Request) -> anyhow::Result<Value> {
        self.expect_ok(request.method(), request.path(), request.body().as_ref())
    }
}
