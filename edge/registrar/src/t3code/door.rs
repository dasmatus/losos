//! The unix socket the shims come through.

use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use losos_t3_core::{Answer, Ask, Limit as Most};
use miette::{Context as _, IntoDiagnostic as _, Result};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::{TcpStream, UnixListener, UnixStream};
use tokio::sync::Semaphore;
use tokio::time::timeout;

use super::boxes::{Boxes, Place};
use super::carry::Carry;
use super::refusal::Refusal;
use crate::action::Action;

/// What the door takes at once, and how long it waits.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub(crate) enum Limit {
    /// Connections: every session, and those still being set up.
    Connections = 64,
    /// Seconds for the shim's line.
    AskSeconds = 10,
    /// Seconds for one box to answer and prove itself.
    DialSeconds = 5,
}

impl Limit {
    pub(crate) fn secs(self) -> Duration {
        Duration::from_secs(u64::from(self as u32))
    }
}

/// The listening socket and what stands behind it.
pub(crate) struct Door {
    listener: UnixListener,
    boxes: Arc<Boxes>,
    room: Arc<Semaphore>,
}

impl Door {
    /// Take the place of the socket an earlier run left. The folder is the
    /// edge module's and carries T3's group on to the socket.
    ///
    /// # Errors
    /// The folder is missing or not writable.
    pub(crate) fn bind(path: &Path, boxes: Arc<Boxes>) -> Result<Self> {
        let open = || {
            match std::fs::remove_file(path) {
                Err(why) if why.kind() != std::io::ErrorKind::NotFound => return Err(why),
                _ => {}
            }
            let listener = UnixListener::bind(path)?;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o660))?;
            Ok(listener)
        };
        let listener = open()
            .into_diagnostic()
            .wrap_err_with(|| format!("open T3 Code's door at {}", path.display()))?;
        Ok(Self {
            listener,
            boxes,
            room: Arc::new(Semaphore::new(Limit::Connections as usize)),
        })
    }

    /// Take connections for as long as the edge runs.
    pub(crate) async fn run(self) {
        loop {
            let mut shim = match self.listener.accept().await {
                Ok((shim, _)) => shim,
                Err(why) => {
                    // Out of file descriptors: a moment frees some.
                    tracing::warn!(target: Action::T3Code.target(), "door: {why}");
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
            };
            let Ok(room) = Arc::clone(&self.room).try_acquire_owned() else {
                // A few bytes into a fresh socket: this does not wait.
                let _ = Self::tell(&mut shim, &Refusal::Full.answer()).await;
                continue;
            };
            let boxes = Arc::clone(&self.boxes);
            tokio::spawn(async move {
                Self::serve(&boxes, shim).await;
                drop(room);
            });
        }
    }

    /// One session, from the shim's line to its end.
    async fn serve(boxes: &Arc<Boxes>, shim: UnixStream) {
        let mut shim = BufReader::new(shim);
        let asked = timeout(Limit::AskSeconds.secs(), Self::ask(&mut shim)).await;
        let reached = match asked {
            Ok(Ok(asked)) => Self::reach(boxes, &asked).await,
            Ok(Err(_)) | Err(_) => Err(Refusal::Unclear),
        };
        let (place, worker) = match reached {
            Ok(reached) => reached,
            Err(refusal) => {
                let _ = Self::tell(shim.get_mut(), &refusal.answer()).await;
                return;
            }
        };
        let answer = Answer::Box(place.host().to_string());
        if Self::tell(shim.get_mut(), &answer).await.is_ok() {
            tracing::info!(target: Action::T3Code.target(), "a session starts on {}", place.host());
            Carry::run(shim, worker).await;
            tracing::info!(target: Action::T3Code.target(), "a session on {} ended", place.host());
        }
    }

    /// The best box that answers, trying each at most once.
    async fn reach(boxes: &Arc<Boxes>, asked: &Ask) -> Result<(Place, TcpStream), Refusal> {
        if !boxes.has_links() {
            return Err(Refusal::NoneConnected);
        }
        let mut tried = Vec::new();
        while let Some(place) = boxes.take(asked.key(), &tried, Instant::now()) {
            let why = match timeout(Limit::DialSeconds.secs(), place.link().dial()).await {
                Ok(Ok(worker)) => return Ok((place, worker)),
                Ok(Err(why)) => why.to_string(),
                Err(_) => "no answer in time".to_string(),
            };
            tracing::warn!(target: Action::T3Code.target(), "passing over {}: {why}", place.host());
            tried.push(place.host().to_string());
        }
        Err(Refusal::NoneAnswered)
    }

    /// The shim's line. What follows it stays in the reader.
    async fn ask(shim: &mut BufReader<UnixStream>) -> io::Result<Ask> {
        let mut line = Vec::new();
        let most = Most::Line.bytes() as u64;
        shim.take(most).read_until(b'\n', &mut line).await?;
        if line.last() != Some(&b'\n') {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ask::read(&line).map_err(io::Error::other)
    }

    /// A few bytes, which a shim that reads nothing cannot hold up for long.
    async fn tell(shim: &mut UnixStream, answer: &Answer) -> io::Result<()> {
        let line = answer.line();
        timeout(Limit::AskSeconds.secs(), shim.write_all(line.as_bytes())).await?
    }
}
