//! Copying a session's bytes, and noticing that it is over.

use std::io;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tokio::io::{split, AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::time::{sleep_until, Instant};

/// Both ends of a session say something every 20 seconds (`Wait::Beat`), so
/// one in which nothing moved for this long has an end that is gone.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
pub(crate) enum Quiet {
    Seconds = 180,
}

impl Quiet {
    fn long(self) -> Duration {
        Duration::from_secs(self as u64)
    }
}

/// When a byte last moved, either way.
struct Moved(Mutex<Instant>);

impl Moved {
    fn new() -> Self {
        Self(Mutex::new(Instant::now()))
    }

    fn note(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
    }

    fn last(&self) -> Instant {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Return once nothing has moved for long enough.
    async fn quiet(&self) {
        while self.last().elapsed() < Quiet::Seconds.long() {
            sleep_until(self.last() + Quiet::Seconds.long()).await;
        }
    }
}

/// One session's two connections, for as long as it lasts.
pub(crate) struct Carry;

impl Carry {
    /// Copy both ways until either side is done or both are silent. The
    /// session's own frames say when an input ends, so a closed side means
    /// it is over.
    pub(crate) async fn run<Shim, Worker>(shim: Shim, worker: Worker)
    where
        Shim: AsyncRead + AsyncWrite,
        Worker: AsyncRead + AsyncWrite,
    {
        let (mut from_shim, mut to_shim) = split(shim);
        let (mut from_worker, mut to_worker) = split(worker);
        let moved = Moved::new();
        tokio::select! {
            _ = Self::copy(&mut from_shim, &mut to_worker, &moved) => {}
            _ = Self::copy(&mut from_worker, &mut to_shim, &moved) => {}
            () = moved.quiet() => {}
        }
        let _ = to_shim.shutdown().await;
        let _ = to_worker.shutdown().await;
    }

    async fn copy(
        from: &mut (impl AsyncRead + Unpin),
        to: &mut (impl AsyncWrite + Unpin),
        moved: &Moved,
    ) -> io::Result<()> {
        let mut buffer = vec![0; 16_384];
        loop {
            let count = from.read(&mut buffer).await?;
            if count == 0 {
                return Ok(());
            }
            moved.note();
            let mut left = &buffer[..count];
            while !left.is_empty() {
                let written = to.write(left).await?;
                if written == 0 {
                    return Err(io::ErrorKind::WriteZero.into());
                }
                moved.note();
                left = &left[written..];
            }
        }
    }
}
