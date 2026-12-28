//! A page's websocket: JSON text both ways, and pings answered.

use actix_ws::{AggregatedMessage, AggregatedMessageStream, Session};
use serde::Serialize;

/// The two halves of one socket.
pub(super) struct PageSocket {
    session: Session,
    stream: AggregatedMessageStream,
}

impl PageSocket {
    pub(super) fn new(session: Session, stream: AggregatedMessageStream) -> Self {
        Self { session, stream }
    }

    /// Sends `msg`; false when the page is gone.
    pub(super) async fn say(&mut self, msg: &impl Serialize) -> bool {
        match serde_json::to_string(msg) {
            Ok(text) => self.session.text(text).await.is_ok(),
            Err(_) => false,
        }
    }

    /// The page's next text; `None` when it is gone or sends anything else.
    pub(super) async fn next_text(&mut self) -> Option<String> {
        loop {
            match self.stream.recv().await?.ok()? {
                AggregatedMessage::Text(text) => return Some(text.to_string()),
                AggregatedMessage::Ping(ping) => self.session.pong(&ping).await.ok()?,
                AggregatedMessage::Pong(_) => {}
                AggregatedMessage::Binary(_) | AggregatedMessage::Close(_) => return None,
            }
        }
    }

    pub(super) async fn ping(&mut self) -> bool {
        self.session.ping(b"").await.is_ok()
    }

    pub(super) async fn close(self) {
        let _ = self.session.close(None).await;
    }
}
