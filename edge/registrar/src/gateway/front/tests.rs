use std::sync::Arc;

use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};

use super::tls_key;

#[tokio::test]
async fn the_key_read_is_the_one_the_front_door_serves() {
    let made = rcgen::generate_simple_self_signed(vec!["edge.example".to_string()]).unwrap();
    let cert = made.cert.der().clone();
    let expected = losos_access::gateway::pin::spki_pin(cert.as_ref()).unwrap();
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let server = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![cert],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(made.signing_key.serialize_der())),
        )
        .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(server));
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let _ = acceptor.accept(tcp).await;
        }
    });

    let got = tls_key("https://edge.example", Some(&addr)).await.unwrap();
    assert_eq!(got, expected);
    assert!(tls_key("http://edge.example", Some(&addr)).await.is_err());
    assert!(tls_key("https://edge.example", Some("127.0.0.1:1"))
        .await
        .is_err());
}
