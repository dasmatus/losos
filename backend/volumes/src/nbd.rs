//! A mounted volume as a disk: an NBD server on a Unix socket, whose one
//! client is the box's kernel.

use std::sync::Arc;

use anyhow::{ensure, Context as _};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::UnixStream;
use tokio::sync::{Mutex, Semaphore};

use crate::block::Size;
use crate::link::Link;
use crate::nbd_hello::Export;
use crate::writer::{Lost, Writer};

/// A request's first number, and a reply's.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Magic {
    Request = 0x2560_9513,
    Reply = 0x6744_6698,
}

/// What the kernel asks of the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Work {
    Read,
    Write,
    Flush,
    Trim,
}

/// The errors a request ends with, as Linux numbers them.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Errno {
    Io = 5,
    Invalid = 22,
}

/// One request, read whole.
struct Asked {
    work: Work,
    /// Whether a write must be on the copies before it is answered.
    forced: bool,
    cookie: u64,
    offset: u64,
    len: u32,
    data: Vec<u8>,
}

/// The volume behind one connection.
pub struct Disk<Port> {
    writer: Arc<Writer<Port>>,
    bytes: u64,
}

impl Work {
    fn numbered(number: u16) -> Option<Self> {
        match number {
            0 => Some(Self::Read),
            1 => Some(Self::Write),
            3 => Some(Self::Flush),
            4 => Some(Self::Trim),
            _ => None,
        }
    }
}

impl From<Lost> for Errno {
    fn from(_: Lost) -> Self {
        Self::Io
    }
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
        Export { bytes: self.bytes }.greet(&mut wire).await?;
        let (mut read, write) = wire.into_split();
        let (disk, write) = (Arc::new(self), Arc::new(Mutex::new(write)));
        // Bounds the memory a burst of requests takes.
        let room = Arc::new(Semaphore::new(32));
        while let Some(asked) = Self::next(&mut read).await? {
            let place = room.clone().acquire_owned().await?;
            let (disk, write) = (disk.clone(), write.clone());
            tokio::spawn(async move {
                let cookie = asked.cookie;
                let answer = disk.act(asked).await;
                if let Err(error) = Self::reply(&write, cookie, answer).await {
                    tracing::warn!("the disk's client is gone: {error:#}");
                }
                drop(place);
            });
        }
        Ok(())
    }

    /// The next request, `None` once the kernel disconnects.
    async fn next(read: &mut OwnedReadHalf) -> anyhow::Result<Option<Asked>> {
        ensure!(read.read_u32().await? == Magic::Request as u32, "not NBD");
        let flags = read.read_u16().await?;
        let number = read.read_u16().await?;
        let cookie = read.read_u64().await?;
        let offset = read.read_u64().await?;
        let len = read.read_u32().await?;
        // Two is NBD's goodbye.
        if number == 2 {
            return Ok(None);
        }
        let work = Work::numbered(number).with_context(|| format!("request {number}"))?;
        let mut data = Vec::new();
        if work == Work::Write {
            ensure!(len <= 32 * 1024 * 1024, "a write too long");
            data.resize(usize::try_from(len)?, 0);
            read.read_exact(&mut data).await?;
        }
        Ok(Some(Asked {
            work,
            forced: flags & 1 == 1,
            cookie,
            offset,
            len,
            data,
        }))
    }

    async fn reply(
        write: &Mutex<OwnedWriteHalf>,
        cookie: u64,
        answer: Result<Vec<u8>, Errno>,
    ) -> anyhow::Result<()> {
        let (errno, data) = match answer {
            Ok(data) => (0, data),
            Err(errno) => (errno as u32, Vec::new()),
        };
        let mut out = Vec::with_capacity(16 + data.len());
        out.extend_from_slice(&(Magic::Reply as u32).to_be_bytes());
        out.extend_from_slice(&errno.to_be_bytes());
        out.extend_from_slice(&cookie.to_be_bytes());
        out.extend_from_slice(&data);
        Ok(write.lock().await.write_all(&out).await?)
    }

    /// The blocks a request covers; it was told to ask for whole ones.
    fn places(&self, asked: &Asked) -> Result<Vec<u64>, Errno> {
        let block = Size::Block as u64;
        let end = asked.offset.checked_add(u64::from(asked.len));
        let end = end.filter(|end| *end <= self.bytes).ok_or(Errno::Invalid)?;
        if !asked.offset.is_multiple_of(block) || !end.is_multiple_of(block) {
            return Err(Errno::Invalid);
        }
        Ok((asked.offset / block..end / block).collect())
    }

    async fn act(&self, asked: Asked) -> Result<Vec<u8>, Errno> {
        match asked.work {
            Work::Read => {
                let blocks = self.writer.read(&self.places(&asked)?).await?;
                let mut out = Vec::with_capacity(blocks.len() * Size::Block as usize);
                for block in blocks {
                    let end = out.len() + Size::Block as usize;
                    out.extend_from_slice(&block);
                    out.resize(end, 0);
                }
                Ok(out)
            }
            Work::Write | Work::Trim => {
                let mut whole = asked.data.chunks(Size::Block as usize);
                let places = self.places(&asked)?.into_iter();
                let blocks = places
                    .map(|index| (index, whole.next().unwrap_or_default().to_vec()))
                    .collect();
                self.writer.write(blocks).await?;
                if asked.forced {
                    self.writer.flush().await?;
                }
                Ok(Vec::new())
            }
            Work::Flush => {
                self.writer.flush().await?;
                Ok(Vec::new())
            }
        }
    }
}
