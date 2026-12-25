//! One request to the registrar's market, as this box.

use crate::edge_call::EdgeCall;
use crate::market::{Config, Op};
use anyhow::Context;
use losos_edge_graph::Who;
use std::path::Path;

#[cfg(test)]
mod tests;

/// `op`, for the edge whose TLS key is `tls_key`.
pub(super) struct MarketCall<'a> {
    curl: &'a Path,
    config: &'a Config,
    op: &'a Op,
    tls_key: &'a str,
}

impl<'a> MarketCall<'a> {
    pub(super) fn new(curl: &'a Path, config: &'a Config, op: &'a Op, tls_key: &'a str) -> Self {
        MarketCall {
            curl,
            config,
            op,
            tls_key,
        }
    }

    /// The registrar's status and body, for [`Op::classify`].
    /// # Errors
    /// When the token cannot be read or the edge does not answer.
    pub(super) fn run(&self) -> anyhow::Result<(u16, String)> {
        let (config, op) = (self.config, self.op);
        let token = std::fs::read_to_string(config.token_file())
            .with_context(|| format!("reading the proxy token {}", config.token_file()))?;
        let token = token.trim();
        let body = op.body(config.appliance_id(), token);
        let body = body.map(|text| serde_json::from_str(&text)).transpose()?;
        let call = EdgeCall::new(
            self.curl,
            config.registrar_url(),
            Who::new(config.appliance_id(), token),
        )
        .pinned(self.tls_key)
        .within(op.timeout_secs())
        .at_most(op.max_reply_bytes());
        let (method, path) = op.route();
        let (status, said) = call.run(method, path, body)?;
        let said = String::from_utf8(said).context("the registrar returned non-UTF-8")?;
        Ok((status, said))
    }
}
