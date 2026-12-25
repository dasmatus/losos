//! The box's side of the handshake with the edge's relay.

use super::pin::Pinned;
use super::{Incoming, Link};
use anyhow::Context;
use losos_calls_core::relay::{Answer, Hello, Relay};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use tokio::sync::mpsc;

/// The edge's relay port as `GET /calls/relay` gives it.
pub struct Edge<'a> {
    /// `host:port` of the relay.
    pub addr: &'a str,
    /// SHA-256 of the relay's certificate.
    pub cert_sha256: [u8; 32],
    /// The box's appliance id and edge token, the pair it registers with.
    pub id: &'a str,
    pub token: &'a str,
}

impl Edge<'_> {
    /// Connect, say who this box is, and start taking packets.
    /// # Errors
    /// When the edge cannot be reached or refuses the hello.
    pub async fn connect(self) -> anyhow::Result<(Link, mpsc::Receiver<Incoming>)> {
        let target = tokio::net::lookup_host(self.addr)
            .await
            .with_context(|| format!("resolving {}", self.addr))?
            .next()
            .with_context(|| format!("{} has no address", self.addr))?;

        // aws-lc-rs puts the X25519MLKEM768 hybrid first in its default key
        // exchanges, so this QUIC handshake is post-quantum where the peer is.
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut tls = rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(Pinned {
                sha256: self.cert_sha256,
                provider,
            }))
            .with_no_client_auth();
        tls.alpn_protocols = vec![Relay::alpn().to_vec()];
        let mut client = quinn::ClientConfig::new(Arc::new(
            quinn::crypto::rustls::QuicClientConfig::try_from(tls)?,
        ));
        client.transport_config(Arc::new(Link::transport()));

        let bind: SocketAddr = if target.is_ipv6() {
            (Ipv6Addr::UNSPECIFIED, 0).into()
        } else {
            (Ipv4Addr::UNSPECIFIED, 0).into()
        };
        let mut endpoint = quinn::Endpoint::client(bind)?;
        endpoint.set_default_client_config(client);
        let conn = endpoint
            .connect(target, Relay::server_name())?
            .await
            .with_context(|| format!("QUIC to the edge at {target}"))?;

        let (mut send, mut recv) = conn.open_bi().await?;
        send.write_all(&serde_json::to_vec(&Hello {
            id: self.id,
            token: self.token,
        })?)
        .await?;
        send.finish()?;
        let answer = tokio::time::timeout(
            Relay::answer_within(),
            recv.read_to_end(Relay::max_answer()),
        )
        .await
        .context("the edge did not answer")??;
        let answer: Answer = serde_json::from_slice(&answer).context("the edge's answer")?;
        let addresses = answer.addresses().map_err(anyhow::Error::msg)?;

        let (tx, rx) = mpsc::channel(4096);
        let datagrams = conn.clone();
        let to_sfu = tx.clone();
        tokio::spawn(async move {
            while let Ok(d) = datagrams.read_datagram().await {
                if let Some(incoming) = Incoming::read(&d) {
                    // A full queue drops the packet, as the network would.
                    if let Err(mpsc::error::TrySendError::Closed(_)) = to_sfu.try_send(incoming) {
                        return;
                    }
                }
            }
        });
        let streams = conn.clone();
        tokio::spawn(async move {
            while let Ok(mut s) = streams.accept_uni().await {
                let tx = tx.clone();
                tokio::spawn(async move {
                    if let Ok(f) = s.read_to_end(Relay::max_frame()).await {
                        if let Some(incoming) = Incoming::read(&f) {
                            let _ = tx.try_send(incoming);
                        }
                    }
                });
            }
        });

        Ok((
            Link {
                conn,
                addresses,
                _endpoint: endpoint,
            },
            rx,
        ))
    }
}
