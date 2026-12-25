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

use super::admit::{Refusal, UserId};
use super::server::State;
use super::sfu::Command;
use actix_web::{web, HttpRequest, HttpResponse};
use actix_ws::{AggregatedMessage, AggregatedMessageStream, Session};
use losos_calls_core::stream::{Asked, Limits, Said};
use tokio::sync::oneshot;

mod ffmpeg;

pub(crate) async fn ws(
    state: web::Data<State>,
    req: HttpRequest,
    body: web::Payload,
) -> actix_web::Result<HttpResponse> {
    let user = state.resolve().resolve(super::person::remote_user(&req));
    let (response, session, stream) = actix_ws::handle(&req, body)?;
    let stream = stream
        .max_frame_size(Limits::chunk())
        .aggregate_continuations()
        .max_continuation_size(Limits::chunk());
    let page = StreamPage { session, stream };
    actix_web::rt::spawn(page.serve(state, user));
    Ok(response)
}

/// The websocket of a page that streams its call.
struct StreamPage {
    session: Session,
    stream: AggregatedMessageStream,
}

impl StreamPage {
    async fn say(&mut self, said: Said) {
        if let Ok(text) = serde_json::to_string(&said) {
            let _ = self.session.text(text).await;
        }
    }

    async fn end(mut self, error: Option<&'static str>) {
        self.say(Said::Ended { error }).await;
        let _ = self.session.close(None).await;
    }

    async fn serve(mut self, state: web::Data<State>, user: Result<UserId, Refusal>) {
        let Some(ffmpeg) = state.ffmpeg().clone() else {
            return self.end(Some("noStreaming")).await;
        };
        let first = tokio::time::timeout(Limits::hello_within(), self.stream.recv()).await;
        let Ok(Some(Ok(AggregatedMessage::Text(first)))) = first else {
            let _ = self.session.close(None).await;
            return;
        };
        let asked = match Asked::read(&first, user) {
            Ok(asked) => asked,
            Err(code) => return self.end(Some(code)).await,
        };
        if let Err(refusal) = Self::broadcast(&state, &asked, true).await {
            return self.end(Some(refusal.code())).await;
        }
        let error = self.pipe(&ffmpeg, asked.rtmp()).await;
        let _ = Self::broadcast(&state, &asked, false).await;
        tracing::info!(
            "p{} stopped streaming call {}{}",
            asked.pid(),
            asked.call().value(),
            error.map_or_default(|code| format!(": {code}"))
        );
        self.end(error).await;
    }

    /// Tell the loop that the call goes out (`on`), or no longer does.
    async fn broadcast(state: &State, asked: &Asked, on: bool) -> Result<(), Refusal> {
        let (reply, answer) = oneshot::channel();
        let command = Command::Broadcast {
            call: asked.call().clone(),
            pid: *asked.pid(),
            user: asked.user().clone(),
            on,
            reply,
        };
        let sent = state.commands().send(command).await;
        sent.map_err(|_| Refusal::NoSuchCall)?;
        answer.await.map_err(|_| Refusal::NoSuchCall)?
    }
}
