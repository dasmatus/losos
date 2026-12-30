//! The pieces the gate's tests stand on: an authority the computer trusts,
//! a box whose certificate can be swapped, and a web view that goes
//! through the gate.

use std::sync::{Arc, Mutex};

use losos_pin_gate::Gate;
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::{ClientConfig, RootCertStore, ServerConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{TlsAcceptor, TlsConnector};

/// An authority the computer trusts, and two certificates it signed for
/// the box's address.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Authority {
    root: CertificateDer<'static>,
    first: (CertificateDer<'static>, PrivateKeyDer<'static>),
    second: (CertificateDer<'static>, PrivateKeyDer<'static>),
}

impl Authority {
    pub(crate) fn new() -> Authority {
        let key = KeyPair::generate().unwrap();
        let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let root = params.self_signed(&key).unwrap().der().clone();
        let issuer = Issuer::new(params, key);
        let leaf = || {
            let key = KeyPair::generate().unwrap();
            let params = CertificateParams::new(vec!["127.0.0.1".to_string()]).unwrap();
            let der = params.signed_by(&key, &issuer).unwrap().der().clone();
            (
                der,
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
            )
        };
        let (first, second) = (leaf(), leaf());
        Authority {
            root,
            first,
            second,
        }
    }

    /// Clients that trust this authority, as a computer with it installed does.
    pub(crate) fn client(roots: &[CertificateDer<'static>]) -> TlsConnector {
        let mut store = RootCertStore::empty();
        for root in roots {
            store.add(root.clone()).unwrap();
        }
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(store)
            .with_no_client_auth();
        TlsConnector::from(Arc::new(config))
    }
}

/// The box: answers each request with the name of the certificate it shows.
#[derive(losos_fields::Fields)]
#[fields(get(port))]
pub(crate) struct Box {
    port: u16,
    shown: Arc<Mutex<(Arc<ServerConfig>, &'static str)>>,
}

impl Box {
    pub(crate) async fn start(
        cert: &(CertificateDer<'static>, PrivateKeyDer<'static>),
        name: &'static str,
    ) -> Box {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let shown = Arc::new(Mutex::new((Box::config(cert), name)));
        let serving = shown.clone();
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                let (config, name) = serving.lock().unwrap().clone();
                tokio::spawn(async move {
                    let Ok(mut tls) = TlsAcceptor::from(config).accept(tcp).await else {
                        return;
                    };
                    let mut request = [0u8; 1024];
                    let _ = tls.read(&mut request).await;
                    let answer = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{name}",
                        name.len()
                    );
                    let _ = tls.write_all(answer.as_bytes()).await;
                    let _ = tls.shutdown().await;
                });
            }
        });
        Box { port, shown }
    }

    fn config(cert: &(CertificateDer<'static>, PrivateKeyDer<'static>)) -> Arc<ServerConfig> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.0.clone()], cert.1.clone_key())
            .unwrap();
        Arc::new(config)
    }

    pub(crate) fn swap(
        &self,
        cert: &(CertificateDer<'static>, PrivateKeyDer<'static>),
        name: &'static str,
    ) {
        *self.shown.lock().unwrap() = (Box::config(cert), name);
    }

    /// A GET through `connector` straight to the box, as the web view did before.
    pub(crate) async fn direct(&self, connector: &TlsConnector) -> std::io::Result<String> {
        let tcp = TcpStream::connect(("127.0.0.1", self.port)).await?;
        let name = ServerName::try_from("127.0.0.1").unwrap();
        let tls = connector.connect(name, tcp).await?;
        Ok(Box::exchange(tls).await)
    }

    async fn exchange<Stream: AsyncReadExt + AsyncWriteExt + Unpin>(mut stream: Stream) -> String {
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
            .await
            .unwrap();
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer).await;
        answer
    }
}

/// The web view: asks the gate for a tunnel, then speaks TLS trusting only
/// the gate's certificate for the box, as the app tells it to.
pub(crate) async fn through_gate(
    gate: &Gate,
    host: &'static str,
    port: u16,
    gate_leaf: &[u8],
) -> String {
    let proxy = gate.proxy_url();
    let address = proxy.trim_start_matches("http://");
    let mut tcp = TcpStream::connect(address).await.unwrap();
    let ask = format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n\r\n");
    tcp.write_all(ask.as_bytes()).await.unwrap();
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0u8; 1];
        if tcp.read(&mut byte).await.unwrap() == 0 {
            break;
        }
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    if !head.starts_with("HTTP/1.1 200") {
        return head;
    }
    let connector = Authority::client(&[CertificateDer::from(gate_leaf.to_vec())]);
    let tls = connector
        .connect(ServerName::try_from(host).unwrap(), tcp)
        .await
        .unwrap();
    Box::exchange(tls).await
}
