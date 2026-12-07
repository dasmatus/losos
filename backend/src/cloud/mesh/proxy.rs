//! Dialling an edgeless peer through a local proxy.
//!
//! `.onion` and `.i2p` names have no meaning to the system resolver. Calling
//! [`tokio_tungstenite::connect_async`] on one would leak the name to the
//! box's DNS resolver (and fail on a box with no such zone). Instead the
//! proxy gets the *hostname* as the target and resolves it on the far side:
//! SOCKS5 does this in its CONNECT request (address type `domainname`), and
//! I2P's HTTP proxy does it in its CONNECT authority line.
//!
//! The WebSocket and TLS handshake then run on the tunnel, with the original
//! host kept as the HTTP Host header and the TLS SNI name. The transport is
//! still encrypted end to end between the two boxes; the proxy sees only the
//! circuit the overlay already provides.

use std::io;
use std::net::{IpAddr, SocketAddr};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Default SOCKS5 port of the Tor daemon.
pub const DEFAULT_SOCKS: &str = "127.0.0.1:9050";
/// Default HTTP proxy port of an I2P router's webconsole.
pub const DEFAULT_I2P: &str = "127.0.0.1:4444";

/// Which local proxy a peer goes through. Only the address is configurable;
/// the protocol follows the peer's transport, never the operator's guess.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proxy {
    /// Tor's SOCKS5 proxy, including remote DNS for `.onion` hosts.
    Socks5(SocketAddr),
    /// I2P's HTTP proxy, using CONNECT for `.i2p` hosts.
    HttpConnect(SocketAddr),
}

impl Proxy {
    /// Where this proxy listens, for diagnostics.
    #[must_use]
    pub const fn address(&self) -> &SocketAddr {
        match self {
            Self::Socks5(a) | Self::HttpConnect(a) => a,
        }
    }
}

/// A proxy failure is distinct from a WebSocket failure: the connection
/// never reached the peer, so retry logic and diagnostics can tell them apart.
#[derive(Debug)]
pub enum ProxyError {
    /// The proxy address could not be parsed from configuration.
    BadAddress(String),
    /// The proxy could not be reached.
    Connect(io::Error),
    /// The proxy spoke an unexpected protocol or refused the target.
    Handshake(String),
}

impl std::fmt::Display for ProxyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadAddress(a) => write!(f, "invalid proxy address {a}"),
            Self::Connect(e) => write!(f, "proxy connection failed: {e}"),
            Self::Handshake(e) => write!(f, "proxy handshake failed: {e}"),
        }
    }
}

impl std::error::Error for ProxyError {}

/// Parse `host:port`. A bare port means localhost; a hostname is resolved
/// only when it is the *proxy* (never the peer), so a typo cannot silently
/// dial the overlay target on the box's own network.
pub async fn parse_address(input: &str) -> Result<SocketAddr, ProxyError> {
    if let Ok(port) = input.parse::<u16>() {
        return Ok(SocketAddr::from(([127, 0, 0, 1], port)));
    }
    let host_port = input
        .rsplit_once(':')
        .ok_or_else(|| ProxyError::BadAddress(input.into()))?;
    let port = host_port
        .1
        .parse::<u16>()
        .map_err(|_| ProxyError::BadAddress(input.into()))?;
    if let Ok(ip) = host_port.0.parse::<IpAddr>() {
        return Ok(SocketAddr::from((ip, port)));
    }
    // A named proxy host is the only address the resolver ever sees; peer
    // names go into the SOCKS/CONNECT request as bytes, not through getaddrinfo.
    let mut addrs = tokio::net::lookup_host(host_port.0)
        .await
        .map_err(|_| ProxyError::BadAddress(input.into()))?;
    addrs
        .next()
        .map(|mut a| {
            a.set_port(port);
            a
        })
        .ok_or_else(|| ProxyError::BadAddress(input.into()))
}

/// Open a TCP connection through the proxy to `host:port` and return the
/// tunnel. `host` is sent as a domain name: the overlay's daemon resolves it.
pub async fn connect(proxy: &Proxy, host: &str, port: u16) -> Result<TcpStream, ProxyError> {
    if !host.is_ascii() || host.is_empty() || host.len() > 255 {
        return Err(ProxyError::Handshake("invalid peer hostname".into()));
    }
    let mut socket = TcpStream::connect(proxy.address())
        .await
        .map_err(ProxyError::Connect)?;
    match proxy {
        Proxy::Socks5(_) => socks5(&mut socket, host, port).await?,
        Proxy::HttpConnect(_) => http_connect(&mut socket, host, port).await?,
    }
    Ok(socket)
}

/// RFC 1928 SOCKS5: no auth, CONNECT with address type 3 (domain name).
async fn socks5(socket: &mut TcpStream, host: &str, port: u16) -> Result<(), ProxyError> {
    socket
        .write_all(&[5, 1, 0])
        .await
        .map_err(|e| ProxyError::Handshake(e.to_string()))?;
    let mut greeting = [0u8; 2];
    socket
        .read_exact(&mut greeting)
        .await
        .map_err(|e| ProxyError::Handshake(e.to_string()))?;
    if greeting != [5, 0] {
        return Err(ProxyError::Handshake(format!(
            "SOCKS5 rejected no-auth greeting: {greeting:?}"
        )));
    }
    let label = host.as_bytes();
    if label.len() > 255 {
        return Err(ProxyError::Handshake("hostname too long".into()));
    }
    let mut request = Vec::with_capacity(label.len() + 7);
    request.extend_from_slice(&[5, 1, 0, 3, label.len() as u8]);
    request.extend_from_slice(label);
    request.extend_from_slice(&port.to_be_bytes());
    socket
        .write_all(&request)
        .await
        .map_err(|e| ProxyError::Handshake(e.to_string()))?;

    let mut reply = [0u8; 4];
    socket
        .read_exact(&mut reply)
        .await
        .map_err(|e| ProxyError::Handshake(e.to_string()))?;
    if reply[1] != 0 {
        return Err(ProxyError::Handshake(format!(
            "SOCKS5 CONNECT refused (reply {})",
            reply[1]
        )));
    }
    // The bound address is variable length: IPv4, IPv6 or another domain.
    let len = match reply[3] {
        1 => 4,
        3 => {
            let mut n = [0u8; 1];
            socket
                .read_exact(&mut n)
                .await
                .map_err(|e| ProxyError::Handshake(e.to_string()))?;
            n[0] as usize
        }
        4 => 16,
        other => {
            return Err(ProxyError::Handshake(format!(
                "unknown SOCKS5 address type {other}"
            )))
        }
    };
    let mut bound = vec![0u8; len + 2];
    socket
        .read_exact(&mut bound)
        .await
        .map_err(|e| ProxyError::Handshake(e.to_string()))?;
    Ok(())
}

/// I2P's HTTP proxy: `CONNECT host:port HTTP/1.1`, then read status headers.
async fn http_connect(socket: &mut TcpStream, host: &str, port: u16) -> Result<(), ProxyError> {
    let request = format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n\r\n");
    socket
        .write_all(request.as_bytes())
        .await
        .map_err(|e| ProxyError::Handshake(e.to_string()))?;
    let mut response = Vec::with_capacity(256);
    let mut byte = [0u8; 1];
    // Bound the read so a broken proxy cannot fill memory; headers are short.
    for _ in 0..16 * 1024 {
        let n = socket
            .read(&mut byte)
            .await
            .map_err(|e| ProxyError::Handshake(e.to_string()))?;
        if n == 0 {
            break;
        }
        response.push(byte[0]);
        if response.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let head = String::from_utf8_lossy(&response);
    let status = head
        .lines()
        .next()
        .ok_or_else(|| ProxyError::Handshake("empty proxy response".into()))?;
    if !status.trim_end().ends_with(" 200") && !status.contains(" 200 ") {
        return Err(ProxyError::Handshake(format!(
            "HTTP proxy CONNECT refused: {}",
            status.trim_end()
        )));
    }
    Ok(())
}
