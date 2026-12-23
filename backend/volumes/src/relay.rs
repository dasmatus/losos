//! The way to another box's copies: this box's hivemind, on a Unix socket
//! only root opens, over the links hivemind keeps with its paired boxes.
//! A connection is for one box; its first frame names it, an empty name
//! being this box. Then each frame is a request, and its answer follows.

use std::path::{Path, PathBuf};

use anyhow::{bail, ensure, Context as _};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio::sync::Mutex;

use crate::link::Link;
use crate::message::{Message, Reply, Request};

/// The length-prefixed frames of the socket.
pub struct Framed;

/// The longest frame either side takes, in bytes.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Limit {
    Frame = 32 * 1024 * 1024,
}

/// One box's copies, reached through hivemind.
pub struct Relay {
    socket: PathBuf,
    name: String,
    /// What hivemind is told: empty for this box.
    to: String,
    open: Mutex<Option<UnixStream>>,
}

impl Framed {
    /// # Errors
    /// The stream's, or the frame is too long.
    pub async fn put<S: AsyncWrite + Unpin>(stream: &mut S, frame: &[u8]) -> anyhow::Result<()> {
        let len = u32::try_from(frame.len())?;
        ensure!(len <= Limit::Frame as u32, "a frame too long");
        stream.write_all(&len.to_le_bytes()).await?;
        stream.write_all(frame).await?;
        Ok(stream.flush().await?)
    }

    /// # Errors
    /// The stream's, or the frame is too long.
    pub async fn take<S: AsyncRead + Unpin>(stream: &mut S) -> anyhow::Result<Vec<u8>> {
        let len = stream.read_u32_le().await?;
        ensure!(len <= Limit::Frame as u32, "a frame too long");
        let mut frame = vec![0; usize::try_from(len)?];
        stream.read_exact(&mut frame).await?;
        Ok(frame)
    }

    /// An answer frame: whether it is one, then its bytes or the reason.
    #[must_use]
    pub fn answer(answer: anyhow::Result<Vec<u8>>) -> Vec<u8> {
        let (first, mut rest) = match answer {
            Ok(bytes) => (1, bytes),
            Err(error) => (0, format!("{error:#}").into_bytes()),
        };
        rest.insert(0, first);
        rest
    }
}

impl Relay {
    /// The box this one is, whose name [`Request::About`] tells.
    #[must_use]
    pub fn here(socket: &Path) -> Self {
        Self::to(socket, "", "")
    }

    /// The copies of the box `name`, `me` being this one.
    #[must_use]
    pub fn to(socket: &Path, name: &str, me: &str) -> Self {
        Self {
            socket: socket.to_path_buf(),
            name: name.to_string(),
            to: if name == me { "" } else { name }.to_string(),
            open: Mutex::new(None),
        }
    }

    async fn connect(&self) -> anyhow::Result<UnixStream> {
        let mut stream = UnixStream::connect(&self.socket)
            .await
            .context("hivemind does not answer")?;
        Framed::put(&mut stream, self.to.as_bytes()).await?;
        Ok(stream)
    }
}

impl Link for Relay {
    fn box_name(&self) -> &str {
        &self.name
    }

    /// The connection is kept only once the answer is whole, so an answer
    /// that came too late is never taken for the next one.
    async fn ask(&self, asked: Message<Request>) -> anyhow::Result<Message<Reply>> {
        let mut open = self.open.lock().await;
        let asked = asked.encode()?;
        let mut stream = match open.take() {
            Some(stream) => stream,
            None => self.connect().await?,
        };
        Framed::put(&mut stream, &asked).await?;
        let answer = Framed::take(&mut stream).await?;
        *open = Some(stream);
        match answer.split_first() {
            Some((1, bytes)) => Message::decode(bytes),
            Some((_, why)) => bail!("{}", String::from_utf8_lossy(why)),
            None => bail!("an empty answer"),
        }
    }
}
