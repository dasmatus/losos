//! A loopback port whose connections are carried to the other end.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use tokio::net::{TcpListener, TcpSocket};
use tokio::sync::mpsc::Sender;

use super::streams::Read;

/// Listening on one port.
pub(crate) struct Listener;

impl Listener {
    /// Stand in for the agent, which would listen here alone.
    ///
    /// # Errors
    /// The port is taken.
    pub(crate) fn alone(port: u16, reads: Sender<Read>) -> io::Result<()> {
        let listener = Self::bind(Ipv4Addr::LOCALHOST.into(), port, false)?;
        tokio::spawn(Self::accept(port, listener, reads));
        Ok(())
    }

    /// Stand in for T3 Code. Several sessions of one T3 Code may do so at
    /// once on this machine, and each of them leads to the same place.
    ///
    /// # Errors
    /// Somebody else has the port.
    pub(crate) fn shared(loopback: Ipv4Addr, port: u16, reads: Sender<Read>) -> io::Result<()> {
        let listener = Self::bind(loopback.into(), port, true)?;
        tokio::spawn(Self::accept(port, listener, reads.clone()));
        // `localhost` may mean this one first.
        if let Ok(listener) = Self::bind(Ipv6Addr::LOCALHOST.into(), port, true) {
            tokio::spawn(Self::accept(port, listener, reads));
        }
        Ok(())
    }

    fn bind(address: IpAddr, port: u16, shared: bool) -> io::Result<TcpListener> {
        let socket = if address.is_ipv4() {
            TcpSocket::new_v4()?
        } else {
            TcpSocket::new_v6()?
        };
        socket.set_reuseaddr(true)?;
        socket.set_reuseport(shared)?;
        socket.bind(SocketAddr::new(address, port))?;
        socket.listen(128)
    }

    async fn accept(port: u16, listener: TcpListener, reads: Sender<Read>) {
        loop {
            let Ok((connection, _)) = listener.accept().await else {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                continue;
            };
            if reads.send(Read::Accepted(port, connection)).await.is_err() {
                return;
            }
        }
    }
}
