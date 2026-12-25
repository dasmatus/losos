//! A box's `.local` name, asked of systemd-resolved for IPv4 alone. The C
//! library's lookup returns the family that answers first, and a box's web
//! server listens on IPv4: an IPv6 answer that wins hides the only address
//! that works, and its link-local half comes without its interface.

use std::io::{Error, ErrorKind, Result};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpStream, UnixStream};

/// The name service, by its Varlink socket.
pub(super) struct LanName {
    socket: PathBuf,
}

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    parameters: Found,
}

#[derive(Deserialize, Default)]
struct Found {
    #[serde(default)]
    addresses: Vec<Address>,
}

#[derive(Deserialize)]
struct Address {
    address: Vec<u8>,
}

impl Default for LanName {
    fn default() -> Self {
        Self {
            socket: "/run/systemd/resolve/io.systemd.Resolve".into(),
        }
    }
}

impl LanName {
    /// Connect to `host`: a `.local` name by its IPv4 address first,
    /// anything else, and a name with no such answer, as the system finds it.
    pub(super) async fn connect(&self, host: &str, port: u16) -> Result<TcpStream> {
        if Self::is_local(host) {
            let found = self.addresses(host, port).await.unwrap_or_default();
            if !found.is_empty() {
                if let Ok(stream) = TcpStream::connect(found.as_slice()).await {
                    return Ok(stream);
                }
            }
        }
        TcpStream::connect((host, port)).await
    }

    fn is_local(host: &str) -> bool {
        host.trim_end_matches('.')
            .to_ascii_lowercase()
            .ends_with(".local")
    }

    async fn addresses(&self, host: &str, port: u16) -> Result<Vec<SocketAddr>> {
        // Family 2 is AF_INET.
        let ask = json!({
            "method": "io.systemd.Resolve.ResolveHostname",
            "parameters": { "name": host, "family": 2 },
        });
        let mut stream = UnixStream::connect(&self.socket).await?;
        stream.write_all(format!("{ask}\0").as_bytes()).await?;
        let mut answer = Vec::new();
        BufReader::new(stream).read_until(0, &mut answer).await?;
        if answer.pop() != Some(0) {
            return Err(Error::from(ErrorKind::UnexpectedEof));
        }
        let reply: Reply = serde_json::from_slice(&answer)?;
        Ok(reply
            .parameters
            .addresses
            .into_iter()
            .filter_map(|found| <[u8; 4]>::try_from(found.address).ok())
            .map(|bytes| SocketAddr::new(IpAddr::V4(Ipv4Addr::from(bytes)), port))
            .collect())
    }
}

#[cfg(test)]
mod tests;
