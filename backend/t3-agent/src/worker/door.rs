//! Letting the edge in, and nobody else.

use std::os::fd::OwnedFd;
use std::process::Stdio;

use anyhow::Context as _;
use losos_t3_core::{Secret, Wait, WorkerSide};
use rustix::rand::{getrandom, GetRandomFlags};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::Command;
use tokio::time::timeout;

use super::settings::Settings;

/// The worker's port.
pub(crate) struct Door;

impl Door {
    /// Take connections for ever.
    ///
    /// # Errors
    /// There is no secret, or the port is taken.
    pub(crate) async fn listen(settings: Settings) -> anyhow::Result<()> {
        let secret = Settings::secret()?;
        let address = Settings::address()?;
        let listener = TcpListener::bind(address)
            .await
            .with_context(|| format!("listening on {address}"))?;
        println!("listening on {}", listener.local_addr()?);
        loop {
            let (connection, _) = match listener.accept().await {
                Ok(accepted) => accepted,
                Err(error) => {
                    eprintln!("losos-t3-worker: {error}");
                    tokio::time::sleep(Wait::Rest.long()).await;
                    continue;
                }
            };
            let (secret, user) = (secret.clone(), settings.user());
            tokio::spawn(async move {
                if let Err(error) = Self::admit(connection, secret, user).await {
                    eprintln!("losos-t3-worker: {error:#}");
                }
            });
        }
    }

    async fn admit(
        mut connection: TcpStream,
        secret: Secret,
        user: Option<(u32, u32)>,
    ) -> anyhow::Result<()> {
        timeout(Wait::Proof.long(), Self::prove(&mut connection, secret))
            .await
            .context("the edge took too long to prove itself")??;
        let connection = connection.into_std()?;
        connection.set_nonblocking(false)?;
        let mut session = Command::new("/proc/self/exe");
        session
            .arg("session")
            .env_clear()
            .envs(Settings::handed_on())
            .stdin(Stdio::from(OwnedFd::from(connection)))
            .stdout(Stdio::null());
        if let Some((user, group)) = user {
            session.uid(user).gid(group);
        }
        let mut session = session.spawn().context("starting a session")?;
        let ended = session.wait().await?;
        if !ended.success() {
            eprintln!("losos-t3-worker: a session ended with {ended}");
        }
        Ok(())
    }

    async fn prove(connection: &mut TcpStream, secret: Secret) -> anyhow::Result<()> {
        let mut nonce = [0; 32];
        getrandom(&mut nonce, GetRandomFlags::empty())?;
        let mut hello = [0; 32];
        connection.read_exact(&mut hello).await?;
        let side = WorkerSide::new(secret, hello, nonce);
        connection.write_all(&side.reply()).await?;
        let mut proof = [0; 32];
        connection.read_exact(&mut proof).await?;
        Ok(side.check(&proof)?)
    }
}
