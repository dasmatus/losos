//! Open a connection to another box. A box answers to all its addresses at
//! once, its public IPv6 address among them, but hivemind's unit lets only
//! the LAN's private ones through and drops the rest without a word. Tried
//! one after the other, a dropped one used up the caller's whole patience.

use std::future::Future;
use std::io;
use std::net::SocketAddr;

use futures_util::future::select_ok;
use losos_hivemind::Error;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::http::Uri;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

#[cfg(test)]
mod tests;

/// The address of another box's hivemind, such as `ws://a.local:2334/link`.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Dialling<'url> {
    url: &'url str,
}

impl Dialling<'_> {
    /// Connect, on the first of its addresses that answers.
    ///
    /// # Errors
    /// [`Error::Malformed`] when it cannot be reached.
    pub async fn connect(&self) -> Result<WebSocketStream<MaybeTlsStream<TcpStream>>, Error> {
        let place = self.place().ok_or(Error::Malformed)?;
        let found = tokio::net::lookup_host(place).await;
        let found: Vec<SocketAddr> = found.map_err(|_| Error::Malformed)?.collect();
        let stream = Self::first(found.into_iter().map(TcpStream::connect)).await;
        let stream = stream.map_err(|_| Error::Malformed)?;
        let opened = tokio_tungstenite::client_async_tls(self.url, stream).await;
        Ok(opened.map_err(|_| Error::Malformed)?.0)
    }

    /// The name and port to look up.
    fn place(&self) -> Option<String> {
        let uri: Uri = self.url.parse().ok()?;
        let usual = if uri.scheme_str() == Some("wss") {
            443
        } else {
            80
        };
        let port = uri.port_u16().unwrap_or(usual);
        Some(format!("{}:{port}", uri.host()?))
    }

    /// What the first of `tries` to succeed gave, all of them started now.
    async fn first<Try, Done>(tries: impl Iterator<Item = Try>) -> io::Result<Done>
    where
        Try: Future<Output = io::Result<Done>>,
    {
        let tries: Vec<_> = tries.map(Box::pin).collect();
        if tries.is_empty() {
            return Err(io::ErrorKind::NotFound.into());
        }
        select_ok(tries).await.map(|(done, _)| done)
    }
}
