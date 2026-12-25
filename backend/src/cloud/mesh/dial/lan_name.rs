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
mod tests {
    use tokio::net::{TcpListener, UnixListener};

    use super::*;

    /// A name service that gives `answer` to one question and returns it.
    async fn ask(answer: &'static str) -> (Result<Vec<SocketAddr>>, String) {
        let folder = tempfile::tempdir().unwrap();
        let names = LanName {
            socket: folder.path().join("resolve"),
        };
        let listener = UnixListener::bind(&names.socket).unwrap();
        let service = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut stream = BufReader::new(stream);
            let mut question = Vec::new();
            stream.read_until(0, &mut question).await.unwrap();
            stream.write_all(answer.as_bytes()).await.unwrap();
            String::from_utf8(question).unwrap()
        });
        let found = names.addresses("labbox.local", 443).await;
        (found, service.await.unwrap())
    }

    #[tokio::test]
    async fn asks_for_ipv4_and_reads_the_address() {
        let (found, question) = ask(concat!(
            r#"{"parameters":{"addresses":[{"ifindex":3,"family":2,"address":[192,168,77,1]}],"#,
            r#""name":"labbox.local","flags":1}}"#,
            "\0"
        ))
        .await;
        assert_eq!(found.unwrap(), ["192.168.77.1:443".parse().unwrap()]);
        assert!(question.contains(r#""family":2"#), "{question}");
        assert!(question.contains(r#""name":"labbox.local""#), "{question}");
    }

    #[tokio::test]
    async fn a_name_nobody_has_finds_nothing() {
        let (found, _) = ask(concat!(
            r#"{"error":"io.systemd.Resolve.NoNameServers","parameters":{}}"#,
            "\0"
        ))
        .await;
        assert_eq!(found.unwrap(), []);
    }

    #[tokio::test]
    async fn an_answer_cut_short_is_an_error() {
        let (found, _) = ask(r#"{"parameters":{"#).await;
        assert!(found.is_err());
    }

    #[tokio::test]
    async fn without_the_service_the_system_lookup_is_used() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let names = LanName {
            socket: "/nowhere/resolve".into(),
        };
        assert!(names.connect("127.0.0.1", port).await.is_ok());
        assert!(LanName::is_local("Labbox.local."));
        assert!(!LanName::is_local("local.example"));
    }
}
