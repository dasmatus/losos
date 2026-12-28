//! The SSE event stream for browser progress updates.

use super::AppState;
use crate::install_watch::state::WatchState;
use actix_web::http::header;
use actix_web::web::Bytes;
use actix_web::{web, HttpResponse};
use futures_core::Stream;
use losos_installer_core::watch::Frame;
use std::future::ready;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll};
use std::time::Duration;
use tokio::sync::mpsc;

/// The SSE handlers for browser progress updates.
pub(super) struct Events;

impl Events {
    pub(super) async fn events(data: web::Data<AppState>) -> HttpResponse {
        ready(()).await;
        let state = Arc::clone(&data.state);
        let (tx, rx) = mpsc::channel::<Bytes>(64);
        actix_web::rt::spawn(async move {
            Self::pump(state, tx).await;
        });
        HttpResponse::Ok()
            .insert_header((header::CONTENT_TYPE, "text/event-stream"))
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .insert_header(("X-Accel-Buffering", "no"))
            .streaming(EventStream { rx })
    }

    async fn pump(state: Arc<WatchState>, tx: mpsc::Sender<Bytes>) {
        if !Self::send(&tx, Frame::opening(&state.snapshot())).await {
            return;
        }
        let mut rx = state.subscribe();
        let mut keepalive = tokio::time::interval(Duration::from_secs(15));
        let _ = keepalive.tick().await;
        loop {
            tokio::select! {
                event = rx.recv() => {
                    let sent = match event {
                        Ok(event) => Self::send(&tx, Frame::change(&event)).await,
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => true,
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    };
                    if !sent {
                        break;
                    }
                }
                _ = keepalive.tick() => {
                    if tx.send(Bytes::from_static(Frame::keepalive().as_bytes())).await.is_err() {
                        break;
                    }
                }
            }
        }
    }

    /// Send `frame`; false when there is none or nobody reads any more.
    async fn send(tx: &mpsc::Sender<Bytes>, frame: Option<String>) -> bool {
        let Some(frame) = frame else {
            return false;
        };
        tx.send(Bytes::from(frame)).await.is_ok()
    }
}

struct EventStream {
    rx: mpsc::Receiver<Bytes>,
}

impl Stream for EventStream {
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().rx.poll_recv(cx).map(|item| item.map(Ok))
    }
}
