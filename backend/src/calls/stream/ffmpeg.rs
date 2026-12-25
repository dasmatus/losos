//! ffmpeg between the page's recording and the RTMP address.

use super::StreamPage;
use actix_web::web;
use actix_ws::AggregatedMessage;
use losos_calls_core::stream::{Backlog, Limits, Rtmp, Said};
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

impl StreamPage {
    /// Run ffmpeg and feed it the page's chunks until either side stops.
    /// Returns why it ended, if not because the page said so.
    pub(super) async fn pipe(&mut self, ffmpeg: &Path, rtmp: &str) -> Option<&'static str> {
        let child = tokio::process::Command::new(ffmpeg)
            .args(Rtmp::ffmpeg_args(rtmp))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn();
        let mut child = match child {
            Ok(c) => c,
            Err(e) => {
                tracing::error!("cannot start ffmpeg: {e}");
                return Some("noStreaming");
            }
        };
        let (Some(mut stdin), Some(stderr)) = (child.stdin.take(), child.stderr.take()) else {
            return Some("noStreaming");
        };
        let secret = rtmp.to_owned();
        actix_web::rt::spawn(async move {
            let mut lines = tokio::io::BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                tracing::warn!("ffmpeg: {}", Rtmp::redact(&line, &secret));
            }
        });
        self.say(Said::Live).await;

        // ffmpeg's stdin is written by a task of its own, so the socket is read
        // as fast as it arrives: a stop from the page is never stuck behind a
        // pipe ffmpeg is slow to drain.
        let (chunks, mut queue) = tokio::sync::mpsc::unbounded_channel::<web::Bytes>();
        let backlog = Arc::new(Backlog::default());
        let mut writer = {
            let backlog = backlog.clone();
            actix_web::rt::spawn(async move {
                while let Some(chunk) = queue.recv().await {
                    stdin.write_all(&chunk).await?;
                    backlog.wrote(chunk.len());
                }
                // End of input: ffmpeg writes what it has and closes the
                // connection.
                drop(stdin);
                Ok::<_, std::io::Error>(())
            })
        };

        let error = loop {
            tokio::select! {
                status = child.wait() => {
                    break match status {
                        Ok(s) => {
                            tracing::warn!("ffmpeg ended early: {s}");
                            Some("streamFailed")
                        }
                        Err(_) => Some("streamFailed"),
                    };
                }
                _ = &mut writer => break Some("streamFailed"),
                msg = self.stream.recv() => match msg {
                    Some(Ok(AggregatedMessage::Binary(chunk))) => {
                        if !backlog.take(chunk.len()) {
                            tracing::warn!("ffmpeg fell {} bytes behind the page", Limits::backlog());
                            break Some("streamFailed");
                        }
                        if chunks.send(chunk).is_err() {
                            break Some("streamFailed");
                        }
                    }
                    Some(Ok(AggregatedMessage::Ping(p))) => {
                        if self.session.pong(&p).await.is_err() {
                            break None;
                        }
                    }
                    Some(Ok(AggregatedMessage::Pong(_))) => {}
                    // A text frame is the page saying stop; a close or a
                    // dropped socket ends the stream the same way.
                    Some(Ok(AggregatedMessage::Text(_) | AggregatedMessage::Close(_)) | Err(_)) | None => {
                        break None
                    }
                },
            }
        };
        // ffmpeg gets what is queued and a while to send it; whatever is left
        // after that is dropped, so the stream ends when the page said so.
        drop(chunks);
        let flushed = tokio::time::timeout(Limits::flush_within(), async {
            if !writer.is_finished() {
                let _ = (&mut writer).await;
            }
            child.wait().await
        })
        .await;
        if flushed.is_err() {
            writer.abort();
            let _ = child.kill().await;
        }
        error
    }
}
