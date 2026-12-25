//! The frames of one connection.

use std::future::Future;

use losos_t3_core::{Broken, Frame, Head};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::sync::mpsc::{channel, OwnedPermit, Receiver, Sender};
use tokio::task::JoinHandle;

/// Reading and writing are tasks of their own: a full connection one way
/// never keeps the other way from moving.
pub(crate) struct Connection {
    incoming: Receiver<anyhow::Result<Frame>>,
    outgoing: Sender<Vec<u8>>,
    writing: JoinHandle<()>,
}

/// Room for one frame on its way out.
pub(crate) struct Room(OwnedPermit<Vec<u8>>);

impl Room {
    /// # Errors
    /// The frame is over the limit.
    pub(crate) fn send(self, frame: &Frame) -> Result<(), Broken> {
        self.0.send(frame.write()?);
        Ok(())
    }
}

impl Connection {
    pub(crate) fn new(
        read: impl AsyncRead + Unpin + Send + 'static,
        write: impl AsyncWrite + Unpin + Send + 'static,
    ) -> Self {
        let (frames, incoming) = channel(16);
        let (outgoing, bytes) = channel(16);
        tokio::spawn(Self::read(read, frames));
        let writing = tokio::spawn(Self::write(write, bytes));
        Self {
            incoming,
            outgoing,
            writing,
        }
    }

    async fn read(mut read: impl AsyncRead + Unpin, frames: Sender<anyhow::Result<Frame>>) {
        loop {
            let frame = Self::frame(&mut read).await;
            let last = !matches!(frame, Ok(Some(_)));
            if let Some(frame) = frame.transpose() {
                if frames.send(frame).await.is_err() {
                    return;
                }
            }
            if last {
                return;
            }
        }
    }

    /// The next frame, or nothing at the end.
    async fn frame(read: &mut (impl AsyncRead + Unpin)) -> anyhow::Result<Option<Frame>> {
        let mut head = [0; 5];
        if read.read_exact(&mut head).await.is_err() {
            return Ok(None);
        }
        let head = Head::read(head)?;
        let mut body = vec![0; head.length()];
        if read.read_exact(&mut body).await.is_err() {
            return Ok(None);
        }
        Ok(Some(head.frame(&body)?))
    }

    async fn write(mut write: impl AsyncWrite + Unpin, mut frames: Receiver<Vec<u8>>) {
        while let Some(frame) = frames.recv().await {
            if write.write_all(&frame).await.is_err() || write.flush().await.is_err() {
                return;
            }
        }
        let _ = write.shutdown().await;
    }

    /// The next frame. Nothing when the other end hung up.
    ///
    /// # Errors
    /// It sent something that is no frame.
    pub(crate) async fn receive(&mut self) -> anyhow::Result<Option<Frame>> {
        self.incoming.recv().await.transpose()
    }

    /// Send one last frame and hang up. What still comes in is read and
    /// dropped: a connection closed with something unread in it may lose
    /// what was sent last.
    pub(crate) async fn end(mut self, frame: Frame) {
        if let Some(room) = self.room().await {
            let _ = room.send(&frame);
        }
        drop(self.outgoing);
        let _ = self.writing.await;
        while self.incoming.recv().await.is_some() {}
    }

    /// Wait until another frame can be sent. Nothing when nobody takes it.
    pub(crate) fn room(&self) -> impl Future<Output = Option<Room>> {
        let outgoing = self.outgoing.clone();
        async move { outgoing.reserve_owned().await.ok().map(Room) }
    }
}
