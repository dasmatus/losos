//! Packets too large for a QUIC datagram go to the box on a stream of
//! their own. A box that reads slowly holds a bounded number of them, for a
//! bounded time; what does not fit is dropped, as UDP drops it.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Semaphore;

/// How many packets one box may have on their way at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpillLimit {
    Packets = 256,
}

/// The one-packet streams to one box.
#[derive(Clone)]
pub(super) struct Spill {
    conn: quinn::Connection,
    places: Arc<Semaphore>,
    /// Media older than this is of no use to the call.
    patience: Duration,
}

impl Spill {
    pub(super) fn new(conn: quinn::Connection) -> Self {
        Self {
            conn,
            places: Arc::new(Semaphore::new(SpillLimit::Packets as usize)),
            patience: Duration::from_secs(2),
        }
    }

    /// Send `frame` on a stream of its own, or drop it while every place is
    /// taken. The task ends with the connection or its patience.
    pub(super) fn carry(&self, frame: Vec<u8>) -> bool {
        let Ok(place) = Arc::clone(&self.places).try_acquire_owned() else {
            return false;
        };
        let conn = self.conn.clone();
        let patience = self.patience;
        tokio::spawn(async move {
            let sent = tokio::time::timeout(patience, async {
                if let Ok(mut stream) = conn.open_uni().await {
                    if stream.write_all(&frame).await.is_ok() {
                        let _ = stream.finish();
                    }
                }
            });
            let _ = sent.await;
            drop(place);
        });
        true
    }
}

#[cfg(test)]
mod tests;
