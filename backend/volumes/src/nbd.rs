//! A mounted volume as a disk: an NBD server on a Unix socket, whose one
//! client is the box's kernel.

use std::sync::Arc;

use anyhow::bail;
use losos_volumes_core::nbd_hello::{Export, Next};
use losos_volumes_core::nbd_request::{Asked, Errno, Work};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::UnixStream;
use tokio::sync::{Mutex, Semaphore};

use crate::link::Link;
use crate::writer::Writer;

/// The volume behind one connection.
pub struct Disk<Port> {
    writer: Arc<Writer<Port>>,
    bytes: u64,
}

impl<Port: Link> Disk<Port> {
    #[must_use]
    pub fn new(writer: Arc<Writer<Port>>, bytes: u64) -> Self {
        Self { writer, bytes }
    }

    /// Serve the disk until the kernel lets go of it.
    ///
    /// # Errors
    /// The connection breaks or speaks something else.
    pub async fn serve(self, mut wire: UnixStream) -> anyhow::Result<()> {
        self.greet(&mut wire).await?;
        let (mut read, write) = wire.into_split();
        let (disk, write) = (Arc::new(self), Arc::new(Mutex::new(write)));
        // Bounds the memory a burst of requests takes.
        let room = Arc::new(Semaphore::new(32));
        while let Some(asked) = Self::next(&mut read).await? {
            let place = room.clone().acquire_owned().await?;
            let (disk, write) = (disk.clone(), write.clone());
            tokio::spawn(async move {
                let cookie = asked.cookie();
                let answer = disk.act(asked).await;
                if let Err(error) = Self::reply(&write, cookie, answer).await {
                    tracing::warn!("the disk's client is gone: {error:#}");
                }
                drop(place);
            });
        }
        Ok(())
    }

    /// Greet a client and tell it the disk; requests follow.
    async fn greet(&self, wire: &mut UnixStream) -> anyhow::Result<()> {
        wire.write_all(&Export::greeting()).await?;
        let client = wire.read_u32().await?;
        loop {
            let mut head = [0; 16];
            wire.read_exact(&mut head).await?;
            let (option, len) = Export::option(&head)?;
            let mut data = vec![0; len];
            wire.read_exact(&mut data).await?;
            let export = Export::new(self.bytes);
            let (answer, next) = export.answer(client, option)?;
            wire.write_all(&answer).await?;
            match next {
                Next::Option => {}
                Next::Requests => return Ok(()),
                Next::Nothing => bail!("the client left"),
            }
        }
    }

    /// The next request, `None` once the kernel disconnects.
    async fn next(read: &mut OwnedReadHalf) -> anyhow::Result<Option<Asked>> {
        let mut head = [0; 28];
        read.read_exact(&mut head).await?;
        let mut asked = Asked::read(&head)?;
        if let Some(asked) = asked.as_mut() {
            read.read_exact(asked.data_mut()).await?;
        }
        Ok(asked)
    }

    async fn reply(
        write: &Mutex<OwnedWriteHalf>,
        cookie: u64,
        answer: Result<Vec<u8>, Errno>,
    ) -> anyhow::Result<()> {
        let out = Asked::reply(cookie, answer);
        Ok(write.lock().await.write_all(&out).await?)
    }

    async fn act(&self, asked: Asked) -> Result<Vec<u8>, Errno> {
        match asked.work() {
            Work::Read => {
                let blocks = self.writer.read(&asked.places(self.bytes)?).await?;
                return Ok(Asked::joined(blocks));
            }
            Work::Write | Work::Trim => {
                self.writer.write(asked.blocks(self.bytes)?).await?;
                if asked.forced() {
                    self.writer.flush().await?;
                }
            }
            Work::Flush => self.writer.flush().await?,
        }
        Ok(Vec::new())
    }
}
