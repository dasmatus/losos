//! The edge's relay, when this box reaches calls through one.

use super::Cli;
use anyhow::Context;
use losos_ctl::calls::relay;

impl Cli {
    /// The edge's relay, when this box reaches calls through one: connected,
    /// with the packets it hands over.
    pub(crate) fn relay(
        &self,
        rt: &tokio::runtime::Runtime,
    ) -> anyhow::Result<Option<(relay::Link, tokio::sync::mpsc::Receiver<relay::Incoming>)>> {
        Ok(
            match (
                &self.relay,
                self.relay_cert,
                &self.relay_id,
                &self.relay_token_file,
            ) {
                (Some(addr), Some(cert_sha256), Some(id), Some(token_file)) => {
                    let token = std::fs::read_to_string(token_file)
                        .with_context(|| format!("reading {}", token_file.display()))?;
                    let (link, incoming) = rt.block_on(
                        relay::Edge::build()
                            .addr(addr)
                            .cert_sha256(cert_sha256)
                            .id(id)
                            .token(token.trim())
                            .done()
                            .connect(),
                    )?;
                    for a in link.addresses() {
                        tracing::info!("media through the edge at {addr}, offered as {a}");
                    }
                    // The edge took this box's port with the connection; without it
                    // nothing can reach a call. Exit, and systemd starts over with
                    // whatever edge the box has then.
                    let watch = link.clone();
                    rt.spawn(async move {
                        let why = watch.closed().await;
                        tracing::error!("the edge relay closed: {why}");
                        std::process::exit(1);
                    });
                    Some((link, incoming))
                }
                _ => None,
            },
        )
    }
}
