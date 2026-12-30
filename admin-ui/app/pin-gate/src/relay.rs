//! One connection from the web view: a box it holds to a pin is opened by
//! the gate and checked before the web view hears a word; anything else is
//! passed through as it is.

use std::io;
use std::sync::Arc;

use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::TlsAcceptor;

use crate::head::{Head, Target};
use crate::upstream::Upstream;
use crate::{Shared, Trust};

/// The answers the gate itself gives.
enum Answer {
    Established,
    BadRequest,
    BadGateway,
}

impl Answer {
    fn bytes(&self) -> &'static [u8] {
        match self {
            Answer::Established => b"HTTP/1.1 200 Connection established\r\n\r\n",
            Answer::BadRequest => {
                b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            }
            Answer::BadGateway => {
                b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            }
        }
    }
}

/// How a connection the gate does not check begins.
enum Opening {
    /// A `CONNECT`: the web view is told the tunnel is up.
    Tunnel,
    /// A plain request: its rewritten head goes to the server.
    Request(Vec<u8>),
}

pub(crate) struct Relay {
    shared: Arc<Shared>,
}

/// The web view's side of one connection, with what was read ahead of use.
type Client = BufReader<TcpStream>;

impl Relay {
    pub(crate) fn new(shared: Arc<Shared>) -> Relay {
        Relay { shared }
    }

    /// Carry the connection to where it goes, or answer why not.
    pub(crate) async fn serve(self, client: TcpStream) {
        let mut client = BufReader::new(client);
        let carried = match Head::read(&mut client).await {
            Ok(Target::Connect { host, port }) => match self.shared.trust_for(&host) {
                Some(trust) => self.pinned(&mut client, &host, port, &trust).await,
                None => self.onward(&mut client, &host, port, Opening::Tunnel).await,
            },
            // A held box is reached over TLS only.
            Ok(Target::Plain { host, .. }) if self.shared.trust_for(&host).is_some() => {
                Err(Answer::BadGateway)
            }
            Ok(Target::Plain { host, port, head }) => {
                self.onward(&mut client, &host, port, Opening::Request(head))
                    .await
            }
            Err(_) => Err(Answer::BadRequest),
        };
        if let Err(answer) = carried {
            // The connection closes after this either way.
            let _ = client.write_all(answer.bytes()).await;
        }
    }

    /// Open the box first, under its pin; only then let the web view in,
    /// under the gate's certificate for that host.
    async fn pinned(
        &self,
        client: &mut Client,
        host: &str,
        port: u16,
        trust: &Trust,
    ) -> Result<(), Answer> {
        let mut upstream = Upstream::open(&self.shared.dial, host, port, trust).await?;
        let server = self.shared.mint.server(host)?;
        client.write_all(Answer::Established.bytes()).await?;
        let Ok(mut inside) = TlsAcceptor::from(server).accept(client).await else {
            return Ok(());
        };
        let _ = tokio::io::copy_bidirectional(&mut inside, &mut upstream).await;
        Ok(())
    }

    /// Any other host, or plain HTTP: connect, open the way, then bytes
    /// both ways; the web view's own checks apply.
    async fn onward(
        &self,
        client: &mut Client,
        host: &str,
        port: u16,
        opening: Opening,
    ) -> Result<(), Answer> {
        let mut far = self.shared.dial.fresh(host, port).await?;
        match opening {
            Opening::Tunnel => client.write_all(Answer::Established.bytes()).await?,
            Opening::Request(head) => far.write_all(&head).await?,
        }
        let _ = tokio::io::copy_bidirectional(client, &mut far).await;
        Ok(())
    }
}

impl From<io::Error> for Answer {
    fn from(_: io::Error) -> Answer {
        Answer::BadGateway
    }
}
