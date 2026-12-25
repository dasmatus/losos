//! Reaching the worker in a box's machine, and the proof both ways
//! ([`DoorSide`]). After that the connection is the shim's.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};

use losos_t3_core::DoorSide;
use ring::rand::{SecureRandom as _, SystemRandom};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use super::Secret;

/// 32 bytes nobody can guess, new for each connection.
pub(crate) struct Nonce;

impl Nonce {
    pub(crate) fn fresh() -> io::Result<[u8; 32]> {
        let mut nonce = [0; 32];
        let filled = SystemRandom::new().fill(&mut nonce);
        filled.map_err(|_| io::Error::other("no random bytes"))?;
        Ok(nonce)
    }
}

/// Where one box's worker is reached, and what it must prove.
#[derive(Debug, Clone)]
pub(crate) struct Link {
    port: u16,
    secret: Secret,
}

impl Link {
    pub(crate) fn new(port: u16, secret: Secret) -> Self {
        Self { port, secret }
    }

    /// Connect and prove both ways. The caller sets the time limit: the
    /// tunnel's port also opens while the box is away.
    ///
    /// # Errors
    /// Nobody is there, or whoever answers does not have the secret.
    pub(crate) async fn dial(&self) -> io::Result<TcpStream> {
        let mut stream =
            TcpStream::connect(SocketAddr::from((Ipv4Addr::LOCALHOST, self.port))).await?;
        // Keys a person types go out at once.
        stream.set_nodelay(true)?;
        let door = DoorSide::new(self.secret.clone(), Nonce::fresh()?);
        stream.write_all(&door.hello()).await?;
        let mut reply = [0; 64];
        stream.read_exact(&mut reply).await?;
        let proof = door.answer(&reply).map_err(|_| {
            let why = "the worker does not have this box's secret";
            io::Error::new(io::ErrorKind::PermissionDenied, why)
        })?;
        stream.write_all(&proof).await?;
        Ok(stream)
    }
}
