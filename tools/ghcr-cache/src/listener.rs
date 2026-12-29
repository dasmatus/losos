//! The listening socket: bound directly, or adopted from systemd.

use std::{
    io,
    net::{SocketAddr, TcpListener, TcpStream},
};

use ghcr_cache_core::Config;

/// One listening socket, however it was obtained.
pub struct Listener {
    tcp_listener: TcpListener,
}

impl Listener {
    /// Wraps an already-bound listener (tests, embedding).
    #[must_use]
    pub fn from_tcp(tcp_listener: TcpListener) -> Listener {
        Listener { tcp_listener }
    }

    /// Binds the configured host and port.
    ///
    /// # Errors
    /// Returns the bind failure when the address cannot be taken.
    pub fn bind(config: &Config) -> io::Result<Listener> {
        let bound = TcpListener::bind((config.host(), config.port()))?;
        Ok(Listener::from_tcp(bound))
    }

    /// Adopts the socket systemd passed on fd 3.
    ///
    /// # Errors
    /// Returns an error when no socket was passed or it is not a TCP listener.
    pub fn systemd() -> io::Result<Listener> {
        let listen_fds = systemd::daemon::listen_fds(false)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
        let raw_fd = listen_fds.iter().next().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "systemd passed no listening socket",
            )
        })?;
        let tcp_listener = systemd::daemon::tcp_listener(raw_fd)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
        Ok(Listener::from_tcp(tcp_listener))
    }

    /// The next pending connection.
    pub(crate) fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        self.tcp_listener.accept()
    }
}
