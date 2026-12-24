use super::super::{CallsRelayOpts, Relay, ALPN};
use super::{Spill, SpillLimit};
use quinn::crypto::rustls::QuicClientConfig;
use rustls::pki_types::CertificateDer;
use std::sync::Arc;
use std::time::Duration;

/// A connection to a peer that takes no stream at all, so nothing sent on
/// one ever leaves, with the endpoints that keep it open.
struct Stuck {
    conn: quinn::Connection,
    _peer: quinn::Connection,
    _ends: [quinn::Endpoint; 2],
}

impl Stuck {
    async fn new() -> Self {
        let opts = CallsRelayOpts {
            listen: "127.0.0.1:0".parse().unwrap(),
            media_ports: (0, 0),
            addresses: Vec::new(),
        };
        let relay = Relay::new(opts).unwrap();
        let listen = "127.0.0.1:0".parse().unwrap();
        let edge = quinn::Endpoint::server(relay.server_config().unwrap(), listen).unwrap();
        let mut dialler = quinn::Endpoint::client(listen).unwrap();
        dialler.set_default_client_config(Self::client(relay.cert.clone()));
        let dialling = dialler
            .connect(edge.local_addr().unwrap(), "losos-calls-relay")
            .unwrap();
        let (peer, conn) = tokio::join!(dialling, async {
            edge.accept().await.unwrap().await.unwrap()
        });
        Self {
            conn,
            _peer: peer.unwrap(),
            _ends: [edge, dialler],
        }
    }

    fn client(cert: CertificateDer<'static>) -> quinn::ClientConfig {
        let mut roots = rustls::RootCertStore::empty();
        roots.add(cert).unwrap();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        tls.alpn_protocols = vec![ALPN.to_vec()];
        let mut transport = quinn::TransportConfig::default();
        transport.max_concurrent_uni_streams(0u32.into());
        let mut config =
            quinn::ClientConfig::new(Arc::new(QuicClientConfig::try_from(tls).unwrap()));
        config.transport_config(Arc::new(transport));
        config
    }
}

#[tokio::test]
async fn a_box_that_takes_nothing_holds_a_bounded_number_of_packets() {
    let stuck = Stuck::new().await;
    let most = SpillLimit::Packets as usize;
    let mut spill = Spill::new(stuck.conn.clone());
    spill.patience = Duration::from_millis(300);
    let carried = (0..4 * most).filter(|_| spill.carry(vec![0; 1500])).count();
    assert_eq!(carried, most);
    // Their time runs out and the places are free again.
    tokio::time::timeout(Duration::from_secs(10), async {
        while spill.places.available_permits() < most {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn the_packets_go_with_the_connection() {
    let stuck = Stuck::new().await;
    let mut spill = Spill::new(stuck.conn.clone());
    spill.patience = Duration::from_hours(1);
    assert!(spill.carry(vec![0; 1500]));
    stuck.conn.close(0u32.into(), b"");
    tokio::time::timeout(Duration::from_secs(10), async {
        while spill.places.available_permits() < SpillLimit::Packets as usize {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
}
