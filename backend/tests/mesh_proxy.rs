//! The mesh dialer's overlay path, against mock proxies on real sockets.
//!
//! No Tor or I2P daemon is involved. These tests prove what the dialer does:
//! it sends the *hostname* to the proxy without resolving it locally, and it
//! completes the WebSocket handshake on the returned tunnel. A real box's
//! `/mesh/v1/link` answers at the far end of the mock proxy.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use futures_util::{SinkExt, StreamExt};
use losos_ctl::cloud::mesh::dial::Dialer;
use losos_ctl::cloud::mesh::link::Frame;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_tungstenite::tungstenite::Message;
use tokio::net::{TcpListener, TcpStream};

/// A 56-character onion, the form the peer table accepts.
fn onion() -> String {
    format!("{}.onion", "a".repeat(56))
}

/// What a mock proxy recorded from the dialer.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Seen {
    /// The target hostname as bytes on the wire, never an IP.
    target: String,
    port: u16,
}

type Record = Arc<Mutex<Vec<Seen>>>;

/// SOCKS5: greet, demand domain-name CONNECT, then tunnel raw bytes to the
/// peer. Records the domain so the test can prove no local DNS was used.
async fn mock_socks5(listener: TcpListener, seen: Record, peer: SocketAddr) {
    loop {
        let Ok((mut client, _)) = listener.accept().await else {
            return;
        };
        let seen = seen.clone();
        tokio::spawn(async move {
            let mut greeting = [0u8; 3];
            if client.read_exact(&mut greeting).await.is_err() {
                return;
            }
            if client.write_all(&[5, 0]).await.is_err() {
                return;
            }
            let mut head = [0u8; 5];
            if client.read_exact(&mut head).await.is_err() || head[3] != 3 {
                return;
            }
            let mut host = vec![0u8; head[4] as usize];
            if client.read_exact(&mut host).await.is_err() {
                return;
            }
            let mut port = [0u8; 2];
            if client.read_exact(&mut port).await.is_err() {
                return;
            }
            seen.lock().expect("mock not poisoned").push(Seen {
                target: String::from_utf8_lossy(&host).into_owned(),
                port: u16::from_be_bytes(port),
            });
            // Bound reply with an IPv4 address; the client must tolerate it.
            if client
                .write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 0, 0])
                .await
                .is_err()
            {
                return;
            }
            let Ok(mut upstream) = TcpStream::connect(peer).await else {
                return;
            };
            let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
        });
    }
}

/// I2P's HTTP proxy: CONNECT to a `.i2p` host, then tunnel raw bytes.
async fn mock_http_proxy(listener: TcpListener, seen: Record, peer: SocketAddr) {
    loop {
        let Ok((mut client, _)) = listener.accept().await else {
            return;
        };
        let seen = seen.clone();
        tokio::spawn(async move {
            let mut data = Vec::new();
            let mut byte = [0u8; 1];
            while !data.ends_with(b"\r\n\r\n") && data.len() < 8192 {
                if client.read(&mut byte).await.ok() != Some(1) {
                    return;
                }
                data.push(byte[0]);
            }
            let request = String::from_utf8_lossy(&data);
            let authority = request
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("");
            let Some((target, port)) = authority.rsplit_once(':') else {
                return;
            };
            seen.lock().expect("mock not poisoned").push(Seen {
                target: target.into(),
                port: port.parse().unwrap_or(0),
            });
            if client
                .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .await
                .is_err()
            {
                return;
            }
            let Ok(mut upstream) = TcpStream::connect(peer).await else {
                return;
            };
            let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
        });
    }
}

/// An echo WebSocket on a real socket, standing in for `/mesh/v1/link`.
/// The dialer only needs the handshake and one frame to prove the tunnel.
async fn echo_peer() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("peer listener");
    let addr = listener.local_addr().expect("peer addr");
    tokio::spawn(async move {
        let Ok((stream, _)) = listener.accept().await else {
            return;
        };
        let Ok(ws) = tokio_tungstenite::accept_async(stream).await else {
            return;
        };
        let (mut sink, mut source) = ws.split();
        while let Some(Ok(m)) = source.next().await {
            match m {
                Message::Close(_) => break,
                Message::Ping(p) => {
                    let _ = sink.send(Message::Pong(p)).await;
                }
                other => {
                    if sink.send(other).await.is_err() {
                        break;
                    }
                }
            }
        }
    });
    addr
}

/// A TLS echo WebSocket, the way an onion service terminates `wss://`.
async fn tls_echo_peer() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("peer listener");
    let addr = listener.local_addr().expect("peer addr");
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).expect("cert");
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(cert.signing_key.serialize_der().into());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("provider versions")
        .with_no_client_auth()
        .with_single_cert(vec![cert.cert.der().clone()], key)
        .expect("server config");
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
    tokio::spawn(async move {
        let Ok((stream, _)) = listener.accept().await else {
            return;
        };
        let Ok(stream) = acceptor.accept(stream).await else {
            return;
        };
        let Ok(ws) = tokio_tungstenite::accept_async(stream).await else {
            return;
        };
        let (mut sink, mut source) = ws.split();
        while let Some(Ok(m)) = source.next().await {
            match m {
                Message::Close(_) => break,
                Message::Ping(p) => {
                    let _ = sink.send(Message::Pong(p)).await;
                }
                other => {
                    if sink.send(other).await.is_err() {
                        break;
                    }
                }
            }
        }
    });
    addr
}

/// Dial `name` through `proxy`, send a real mesh frame and assert the link
/// answered. The peer name here is a fake overlay name; only the mock proxy
/// sees it, and it forwards to a real box on localhost.
async fn dial_through(kind: &str, name: &str, proxy: SocketAddr, secure: bool) {
    let mut dialer = Dialer { self_signed: secure, ..Default::default() };
    let scheme = if secure { "wss" } else { "ws" };
    dialer
        .urls
        .insert(name.into(), format!("{scheme}://{name}/mesh/v1/link"));
    let address = proxy.to_string();
    if kind == "socks" {
        dialer.socks = Some(address);
    } else {
        dialer.i2p_proxy = Some(address);
    }
    let (tx, mut rx) = dialer.dial(name).await.expect("dial through proxy");
    tx.send(Frame::Text("hello from the tunnel".into()))
        .await
        .expect("send frame");
    let frame = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
        .await
        .expect("frame before timeout")
        .expect("frame from peer");
    assert_eq!(frame, Frame::Text("hello from the tunnel".into()));
}

#[actix_web::test]
async fn socks5_gets_the_onion_hostname_and_the_link_works() {
    let peer = echo_peer().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("proxy listener");
    let addr = listener.local_addr().expect("proxy addr");
    let seen: Record = Arc::new(Mutex::new(Vec::new()));
    tokio::spawn(mock_socks5(listener, seen.clone(), peer));
    let name = onion();
    dial_through("socks", &name, addr, false).await;
    let all = seen.lock().expect("not poisoned");
    assert_eq!(
        all.last(),
        Some(&Seen {
            target: name,
            port: 80,
        })
    );
}

/// The real onion shape: `wss://` through SOCKS5, TLS ending at the onion
/// service. Proves TLS is negotiated on the tunnel, not on a direct socket.
#[actix_web::test]
async fn wss_onion_dial_completes_tls_through_socks5() {
    let peer = tls_echo_peer().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("proxy listener");
    let addr = listener.local_addr().expect("proxy addr");
    let seen: Record = Arc::new(Mutex::new(Vec::new()));
    tokio::spawn(mock_socks5(listener, seen.clone(), peer));
    let name = onion();
    dial_through("socks", &name, addr, true).await;
    let all = seen.lock().expect("not poisoned");
    assert_eq!(
        all.last(),
        Some(&Seen {
            target: name,
            port: 443,
        })
    );
}

#[actix_web::test]
async fn http_proxy_gets_the_i2p_hostname_and_the_link_works() {
    let peer = echo_peer().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("proxy listener");
    let addr = listener.local_addr().expect("proxy addr");
    let seen: Record = Arc::new(Mutex::new(Vec::new()));
    tokio::spawn(mock_http_proxy(listener, seen.clone(), peer));
    let name = "destination.b32.i2p";
    dial_through("i2p", name, addr, false).await;
    let all = seen.lock().expect("not poisoned");
    assert_eq!(
        all.last(),
        Some(&Seen {
            target: name.into(),
            port: 80,
        })
    );
}
