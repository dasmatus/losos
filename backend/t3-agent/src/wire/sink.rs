//! Writing one stream here, without keeping anything else waiting.

use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use losos_t3_core::{Limit, Stream};
use tokio::io::{AsyncWrite, AsyncWriteExt as _};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::Notify;
use tokio::task::JoinHandle;

use super::streams::Note;

/// One stream that is written here.
pub(crate) struct Sink {
    bytes: UnboundedSender<Vec<u8>>,
    behind: Behind,
    task: JoinHandle<()>,
}

/// How far all sinks of a session are behind, also those that have ended.
#[derive(Clone, Default)]
pub(crate) struct Behind {
    waiting: Arc<AtomicUsize>,
    drained: Arc<Notify>,
}

impl Behind {
    /// Bytes in many small parts take more room than their own.
    fn weight(bytes: &[u8]) -> usize {
        bytes.len() + 64
    }

    fn add(&self, bytes: &[u8]) {
        self.waiting
            .fetch_add(Self::weight(bytes), Ordering::Relaxed);
    }

    fn done(&self, bytes: &[u8]) {
        self.waiting
            .fetch_sub(Self::weight(bytes), Ordering::Relaxed);
        self.drained.notify_one();
    }

    pub(crate) fn is_little(&self) -> bool {
        self.waiting.load(Ordering::Relaxed) < Limit::Behind.bytes()
    }

    /// For the wait until it is less.
    pub(crate) fn drained(&self) -> Arc<Notify> {
        Arc::clone(&self.drained)
    }
}

impl Sink {
    /// `write` may take a while to be there, or never be.
    pub(crate) fn new<Write: AsyncWrite + Unpin + Send + 'static>(
        stream: Stream,
        write: impl Future<Output = Option<Write>> + Send + 'static,
        behind: Behind,
        notes: UnboundedSender<Note>,
    ) -> Self {
        let (bytes, from_bytes) = unbounded_channel();
        let writer = Writer {
            stream,
            bytes: from_bytes,
            behind: behind.clone(),
            notes,
        };
        let task = tokio::spawn(async move { writer.run(write.await).await });
        Self {
            bytes,
            behind,
            task,
        }
    }

    pub(crate) fn write(&self, bytes: Vec<u8>) {
        self.behind.add(&bytes);
        if let Err(refused) = self.bytes.send(bytes) {
            self.behind.done(&refused.0);
        }
    }

    /// The task that writes the rest and closes the stream.
    pub(crate) fn end(self) -> JoinHandle<()> {
        self.task
    }
}

struct Writer {
    stream: Stream,
    bytes: UnboundedReceiver<Vec<u8>>,
    behind: Behind,
    notes: UnboundedSender<Note>,
}

impl Writer {
    async fn run(mut self, mut write: Option<impl AsyncWrite + Unpin>) {
        while let Some(bytes) = self.bytes.recv().await {
            if let Some(open) = &mut write {
                if open.write_all(&bytes).await.is_err() || open.flush().await.is_err() {
                    write = None;
                    let _ = self.notes.send(Note::Broken(self.stream));
                }
            }
            self.behind.done(&bytes);
        }
        if let Some(mut open) = write {
            let _ = open.shutdown().await;
        }
    }
}
