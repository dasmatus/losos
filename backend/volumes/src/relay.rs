//! The way to another box's copies: this box's hivemind, on a Unix socket
//! only root opens, over the links hivemind keeps with its paired boxes.
//! A connection is for one box; its first frame names it, an empty name
//! being this box. Then each frame is a request, and its answer follows.

use std::path::PathBuf;

use anyhow::Context as _;
use losos_volumes_core::frame::Frame;
use losos_volumes_core::placing::Reach;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio::sync::Mutex;

use crate::link::Link;
use crate::message::{Message, Reply, Request};
use crate::timer::Timer;

/// The length-prefixed frames of the socket.
pub struct Framed;

/// Every box's copies, behind the socket of this box's hivemind.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Hivemind(PathBuf);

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
        stream.write_all(&Frame::length(frame)?).await?;
        stream.write_all(frame).await?;
        Ok(stream.flush().await?)
    }

    /// # Errors
    /// The stream's, or the frame is too long.
    pub async fn take<S: AsyncRead + Unpin>(stream: &mut S) -> anyhow::Result<Vec<u8>> {
        let mut len = [0; 4];
        stream.read_exact(&mut len).await?;
        let mut frame = vec![0; Frame::follows(len)?];
        stream.read_exact(&mut frame).await?;
        Ok(frame)
    }

    /// An answer frame ([`Frame::answer`]).
    #[must_use]
    pub fn answer(answer: anyhow::Result<Vec<u8>>) -> Vec<u8> {
        Frame::answer(answer)
    }
}

impl Reach for Hivemind {
    type Port = Relay;

    fn to(&self, name: &str, me: &str) -> Relay {
        Relay {
            socket: self.0.clone(),
            name: name.to_string(),
            to: if name == me { "" } else { name }.to_string(),
            open: Mutex::new(None),
        }
    }

    fn random() -> anyhow::Result<[u8; 16]> {
        let mut bytes = [0u8; 16];
        aws_lc_rs::rand::fill(&mut bytes)
            .ok()
            .context("no random bytes")?;
        Ok(bytes)
    }
}

impl Relay {
    async fn connect(&self) -> anyhow::Result<UnixStream> {
        let mut stream = UnixStream::connect(&self.socket)
            .await
            .context("hivemind does not answer")?;
        Framed::put(&mut stream, self.to.as_bytes()).await?;
        Ok(stream)
    }
}

impl Link for Relay {
    type Clock = Timer;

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
        Frame::read_answer(&answer)
    }
}
