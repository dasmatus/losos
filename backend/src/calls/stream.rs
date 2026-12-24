//! Podcast mode's way out: a member's recording of the call, piped through
//! ffmpeg to an RTMP address.
//!
//! The picture is put together in the streaming member's browser, from
//! frames that browser decrypted (`admin-ui/app/src/calls/podcast.ts`),
//! because a live stream is public and the box must not hold a key to the
//! call. Browsers cannot speak RTMP, so the browser sends its `WebM`
//! recording here over a websocket and ffmpeg turns it into H.264 and AAC
//! in FLV for the address. The box sees what is about to be public anyway
//! and nothing else.
//!
//! ```text
//!   page                                      SFU
//!   {call, pid, rtmp}                   ──►
//!                                       ◄──   {"type":"live"}
//!   WebM chunks, binary frames          ──►   ffmpeg stdin → rtmp
//!                                       ◄──   {"type":"ended","error"?}
//! ```
//!
//! The address carries the stream key, so it never goes into a log line:
//! ffmpeg's own errors are logged with the address cut out.

use super::admit::{CallId, Refusal, UserId};
use super::server::State;
use super::sfu::Command;
use actix_web::{web, HttpRequest, HttpResponse};
use actix_ws::{AggregatedMessage, Session};
use losos_calls_core::stream::{Hello, Limits, Rtmp};
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::sync::oneshot;

pub(crate) async fn ws(
    state: web::Data<State>,
    req: HttpRequest,
    body: web::Payload,
) -> actix_web::Result<HttpResponse> {
    let user = state.resolve.resolve(super::person::remote_user(&req));
    let (response, session, stream) = actix_ws::handle(&req, body)?;
    let stream = stream
        .max_frame_size(Limits::chunk())
        .aggregate_continuations()
        .max_continuation_size(Limits::chunk());
    actix_web::rt::spawn(serve(state.into_inner(), session, stream, user));
    Ok(response)
}

async fn say(session: &mut Session, v: serde_json::Value) {
    let _ = session.text(v.to_string()).await;
}

async fn end(mut session: Session, error: Option<&str>) {
    say(
        &mut session,
        serde_json::json!({ "type": "ended", "error": error }),
    )
    .await;
    let _ = session.close(None).await;
}

async fn serve(
    state: Arc<State>,
    mut session: Session,
    mut stream: actix_ws::AggregatedMessageStream,
    user: Result<UserId, Refusal>,
) {
    let Some(ffmpeg) = state.ffmpeg.clone() else {
        return end(session, Some("noStreaming")).await;
    };
    let first = tokio::time::timeout(Limits::hello_within(), stream.recv()).await;
    let Ok(Some(Ok(AggregatedMessage::Text(first)))) = first else {
        let _ = session.close(None).await;
        return;
    };
    let Ok(hello) = serde_json::from_str::<Hello>(&first) else {
        return end(session, Some("badMessage")).await;
    };
    if !Rtmp::valid(&hello.rtmp) {
        return end(session, Some("badAddress")).await;
    }
    let checked = async {
        let call = CallId::parse(&hello.call)?;
        Ok::<_, Refusal>((call, user?))
    }
    .await;
    let (call, user) = match checked {
        Ok(x) => x,
        Err(r) => return end(session, Some(r.code())).await,
    };
    let broadcast = |on: bool| {
        let (reply, answer) = oneshot::channel();
        let cmd = Command::Broadcast {
            call: call.clone(),
            pid: hello.pid,
            user: user.clone(),
            on,
            reply,
        };
        let commands = state.commands.clone();
        async move {
            commands.send(cmd).await.map_err(|_| Refusal::NoSuchCall)?;
            answer.await.map_err(|_| Refusal::NoSuchCall)?
        }
    };
    if let Err(r) = broadcast(true).await {
        return end(session, Some(r.code())).await;
    }
    let error = pipe(&ffmpeg, &hello.rtmp, &mut session, &mut stream).await;
    let _ = broadcast(false).await;
    tracing::info!(
        "p{} stopped streaming call {}{}",
        hello.pid,
        call.0,
        error.map_or_default(|e| format!(": {e}"))
    );
    end(session, error).await;
}

/// Run ffmpeg and feed it the page's chunks until either side stops.
/// Returns why it ended, if not because the page said so.
async fn pipe(
    ffmpeg: &Path,
    rtmp: &str,
    session: &mut Session,
    stream: &mut actix_ws::AggregatedMessageStream,
) -> Option<&'static str> {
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
    say(session, serde_json::json!({ "type": "live" })).await;

    // ffmpeg's stdin is written by a task of its own, so the socket is read
    // as fast as it arrives: a stop from the page is never stuck behind a
    // pipe ffmpeg is slow to drain.
    let (chunks, mut queue) = tokio::sync::mpsc::unbounded_channel::<web::Bytes>();
    let backlog = Arc::new(AtomicUsize::new(0));
    let mut writer = {
        let backlog = backlog.clone();
        actix_web::rt::spawn(async move {
            while let Some(chunk) = queue.recv().await {
                stdin.write_all(&chunk).await?;
                backlog.fetch_sub(chunk.len(), Ordering::Relaxed);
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
            msg = stream.recv() => match msg {
                Some(Ok(AggregatedMessage::Binary(chunk))) => {
                    if backlog.fetch_add(chunk.len(), Ordering::Relaxed) + chunk.len() > Limits::backlog() {
                        tracing::warn!("ffmpeg fell {} bytes behind the page", Limits::backlog());
                        break Some("streamFailed");
                    }
                    if chunks.send(chunk).is_err() {
                        break Some("streamFailed");
                    }
                }
                Some(Ok(AggregatedMessage::Ping(p))) => {
                    if session.pong(&p).await.is_err() {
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
