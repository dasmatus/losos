//! The ends of the session's streams on this machine: the agent's own three
//! and the connections that are carried.

use std::collections::BTreeMap;
use std::future::Future;
use std::net::Ipv4Addr;
use std::sync::Arc;

use losos_t3_core::{Exit, Limit, Stream};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite};
use tokio::net::TcpStream;
use tokio::sync::mpsc::{
    channel, unbounded_channel, Receiver, Sender, UnboundedReceiver, UnboundedSender,
};
use tokio::sync::{oneshot, Notify};
use tokio::task::{AbortHandle, JoinHandle};

use super::sink::{Behind, Sink};

/// Something that was read here and has to go to the other end.
#[derive(Debug)]
pub(crate) enum Read {
    Bytes(Stream, Vec<u8>),
    End(Stream),
    /// Somebody connected to a port that is carried.
    Accepted(u16, TcpStream),
}

/// Something that happened here and does not wait behind any file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Note {
    /// Nobody reads this stream any more.
    Broken(Stream),
    /// The shim was sent this signal.
    Signal(i32),
    /// The agent ended.
    Exited(Exit),
    /// And so did everything it left behind.
    Cleared,
}

/// Every open stream.
pub(crate) struct Streams {
    sinks: BTreeMap<Stream, Sink>,
    sources: BTreeMap<Stream, AbortHandle>,
    ending: Vec<JoinHandle<()>>,
    behind: Behind,
    reads: Sender<Read>,
    notes: UnboundedSender<Note>,
}

/// How many connections one session may carry at a time.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
pub(super) enum Most {
    Carried = 256,
}

impl Streams {
    pub(crate) fn new() -> (Self, Receiver<Read>, UnboundedReceiver<Note>) {
        let (reads, from_reads) = channel(4);
        let (notes, from_notes) = unbounded_channel();
        let streams = Self {
            sinks: BTreeMap::new(),
            sources: BTreeMap::new(),
            ending: Vec::new(),
            behind: Behind::default(),
            reads,
            notes,
        };
        (streams, from_reads, from_notes)
    }

    pub(crate) fn notes(&self) -> UnboundedSender<Note> {
        self.notes.clone()
    }

    pub(crate) fn reads(&self) -> Sender<Read> {
        self.reads.clone()
    }

    /// Read a stream here and pass it on.
    pub(crate) fn source(&mut self, stream: Stream, read: impl AsyncRead + Unpin + Send + 'static) {
        let task = tokio::spawn(Self::read(stream, read, self.reads()));
        self.sources.insert(stream, task.abort_handle());
    }

    async fn read(stream: Stream, mut read: impl AsyncRead + Unpin, reads: Sender<Read>) {
        let mut buffer = vec![0; Limit::Block.bytes()];
        while let Ok(length @ 1..) = read.read(&mut buffer).await {
            let bytes = buffer[..length].to_vec();
            if reads.send(Read::Bytes(stream, bytes)).await.is_err() {
                return;
            }
        }
        let _ = reads.send(Read::End(stream)).await;
    }

    /// Write what comes for a stream here.
    pub(crate) fn sink(&mut self, stream: Stream, write: impl AsyncWrite + Unpin + Send + 'static) {
        self.sink_task(stream, async { Some(write) });
    }

    fn sink_task<Write: AsyncWrite + Unpin + Send + 'static>(
        &mut self,
        stream: Stream,
        write: impl Future<Output = Option<Write>> + Send + 'static,
    ) {
        let sink = Sink::new(stream, write, self.behind.clone(), self.notes());
        self.sinks.insert(stream, sink);
    }

    /// Whether one more connection can be carried under this name. Those
    /// that are over no longer count.
    pub(crate) fn has_room(&mut self, stream: Stream) -> bool {
        self.ending.retain(|task| !task.is_finished());
        self.sources.retain(|_, task| !task.is_finished());
        let most = Most::Carried as usize;
        let taken = self.sinks.contains_key(&stream) || self.sources.contains_key(&stream);
        !taken && self.sinks.len() + self.ending.len() < most && self.sources.len() < most
    }

    /// Carry a connection somebody made here.
    pub(crate) fn accept(&mut self, stream: Stream, connection: TcpStream) {
        let (read, write) = connection.into_split();
        self.source(stream, read);
        self.sink(stream, write);
    }

    /// Connect to a loopback port here. What comes before that is done waits.
    pub(crate) fn dial(&mut self, stream: Stream, loopback: Ipv4Addr, port: u16) {
        let reads = self.reads();
        let (connected, read) = oneshot::channel();
        self.sink_task(stream, async move {
            let connection = match TcpStream::connect((loopback, port)).await {
                Ok(connection) => Ok(connection),
                Err(_) => TcpStream::connect(("::1", port)).await,
            };
            let (read, write) = connection.ok()?.into_split();
            connected.send(read).ok()?;
            Some(write)
        });
        let source = tokio::spawn(async move {
            match read.await {
                Ok(read) => Self::read(stream, read, reads).await,
                // Nobody listens there: the connection is closed at once.
                Err(_) => drop(reads.send(Read::End(stream)).await),
            }
        });
        self.sources.insert(stream, source.abort_handle());
    }

    /// Pass bytes from the other end to their stream, if anybody reads it.
    pub(crate) fn write(&self, stream: Stream, bytes: Vec<u8>) {
        if let Some(sink) = self.sinks.get(&stream) {
            sink.write(bytes);
        }
    }

    /// The other end is done with a stream. The first time nothing more is
    /// written here. When that is so already nothing is read here either,
    /// and this says so.
    pub(crate) fn end(&mut self, stream: Stream) -> bool {
        if let Some(sink) = self.sinks.remove(&stream) {
            self.ending.retain(|task| !task.is_finished());
            self.ending.push(sink.end());
            return false;
        }
        let source = self.sources.remove(&stream);
        source.inspect(AbortHandle::abort).is_some()
    }

    /// Wait until everything that came for these streams is written.
    pub(crate) async fn finish(&mut self, streams: &[Stream]) {
        for stream in streams {
            if let Some(sink) = self.sinks.remove(stream) {
                self.ending.push(sink.end());
            }
        }
        for task in self.ending.drain(..) {
            let _ = task.await;
        }
    }

    /// Whether every stream keeps up. While one does not, nothing more is
    /// taken from the other end, which then waits as well.
    pub(crate) fn keep_up(&self) -> bool {
        self.behind.is_little()
    }

    /// For the wait until one of them has caught up a little.
    pub(crate) fn drained(&self) -> Arc<Notify> {
        self.behind.drained()
    }
}
