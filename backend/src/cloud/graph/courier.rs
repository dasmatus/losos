//! Hands a field's call from the schema, which may run on any thread, to
//! the worker that holds the routes.

use losos_graph::{Answer, Call, Carried, Carrier};
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::{mpsc, oneshot};

/// A call, and where its answer goes.
pub(super) type Errand = (Call, oneshot::Sender<Answer>);

pub(super) struct Courier {
    errands: mpsc::UnboundedSender<Errand>,
    /// Calls this request may still make.
    left: AtomicUsize,
}

impl Courier {
    pub(super) fn new(calls: usize) -> (Courier, mpsc::UnboundedReceiver<Errand>) {
        let (errands, taken) = mpsc::unbounded_channel();
        let left = AtomicUsize::new(calls);
        (Courier { errands, left }, taken)
    }

    fn refusal(status: u16, code: &str, message: &str) -> Answer {
        Answer {
            status,
            body: serde_json::json!({ "error": message, "code": code }),
        }
    }
}

impl Carrier for Courier {
    fn carry(&self, call: Call) -> Carried {
        let allowed = self
            .left
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
                left.checked_sub(1)
            });
        if allowed.is_err() {
            let refused = Courier::refusal(429, "tooMany", "too many fields in one request");
            return Box::pin(std::future::ready(refused));
        }
        let (reply, answer) = oneshot::channel();
        // A failed send drops `reply`, which ends `answer` below.
        let _ = self.errands.send((call, reply));
        Box::pin(async move {
            answer
                .await
                .unwrap_or_else(|_| Courier::refusal(500, "internal", "the call was dropped"))
        })
    }
}
