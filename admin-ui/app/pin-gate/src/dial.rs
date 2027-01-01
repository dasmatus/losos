//! Connecting to a host by its name. The address a box last answered on is
//! kept, so a page's many connections do not each ask the network.

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::net::TcpStream;

use crate::names::Names;

#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Dial {
    names: Arc<dyn Names>,
    answered: Mutex<HashMap<String, SocketAddr>>,
}

impl Dial {
    /// Connect to the first of `host`'s addresses that takes it.
    pub(crate) async fn fresh(&self, host: &str, port: u16) -> io::Result<TcpStream> {
        TcpStream::connect(&self.addresses(host, port).await?[..]).await
    }

    /// Connect to where `host` last answered. Nothing when it has not, or
    /// when that address does not take the connection within two seconds.
    pub(crate) async fn again(&self, host: &str, port: u16) -> Option<TcpStream> {
        let mut address = self.known().get(host).copied()?;
        address.set_port(port);
        tokio::time::timeout(Duration::from_secs(2), TcpStream::connect(address))
            .await
            .ok()?
            .ok()
    }

    /// `host` proved itself over `tcp`: keep that address.
    pub(crate) fn keep(&self, host: &str, tcp: &TcpStream) {
        if let Ok(address) = tcp.peer_addr() {
            self.known().insert(host.to_string(), address);
        }
    }

    /// The kept address of `host` did not lead to it.
    pub(crate) fn forget(&self, host: &str) {
        self.known().remove(host);
    }

    async fn addresses(&self, host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
        if let Ok(address) = host.parse::<IpAddr>() {
            return Ok(vec![(address, port).into()]);
        }
        let (names, host) = (self.names.clone(), host.to_string());
        tokio::task::spawn_blocking(move || names.addresses(&host, port))
            .await
            .map_err(io::Error::other)?
    }

    fn known(&self) -> MutexGuard<'_, HashMap<String, SocketAddr>> {
        self.answered.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
