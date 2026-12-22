//! The pages that ring: `GET /calls/api/rings` and `POST /calls/api/decline`.

use super::super::admit::{CallId, UserId};
use super::super::person::remote_user;
use super::super::rings_wire::{DeclineCall, RingMsg};
use super::super::sfu::Command;
use super::super::wire::CreateCall;
use super::{refused, State};
use actix_web::{web, HttpRequest, HttpResponse};
use actix_ws::{AggregatedMessageStream, Session};
use std::time::Duration;
use tokio::sync::mpsc;

/// The handlers for a person's pages outside LosOS Chat.
pub(super) struct RingPages;

impl RingPages {
    /// A ping this often keeps nginx from closing a quiet socket.
    fn ping_every() -> Duration {
        Duration::from_secs(50)
    }

    /// Then the page opens a new one, and nginx asks LosOS Login again: a
    /// person signed out of the box stops hearing its calls.
    fn lasts() -> Duration {
        Duration::from_mins(15)
    }

    pub(super) async fn open(
        state: web::Data<State>,
        req: HttpRequest,
        body: web::Payload,
    ) -> actix_web::Result<HttpResponse> {
        let user = match state.resolve.resolve(remote_user(&req)) {
            Ok(user) => user,
            Err(refusal) => return Ok(refused(refusal)),
        };
        let (out, heard) = mpsc::unbounded_channel();
        if state
            .commands
            .send(Command::Watch { user, out })
            .await
            .is_err()
        {
            return Ok(HttpResponse::ServiceUnavailable().finish());
        }
        let (response, session, stream) = actix_ws::handle(&req, body)?;
        let stream = stream.max_frame_size(1024).aggregate_continuations();
        actix_web::rt::spawn(Self::pass_on(session, stream, heard));
        Ok(response)
    }

    /// Everything the loop says goes to the page; the page says nothing.
    async fn pass_on(
        mut session: Session,
        mut stream: AggregatedMessageStream,
        mut heard: mpsc::UnboundedReceiver<RingMsg>,
    ) {
        let mut ping = tokio::time::interval(Self::ping_every());
        let end = tokio::time::sleep(Self::lasts());
        tokio::pin!(end);
        loop {
            let alive = tokio::select! {
                said = heard.recv() => match said.map(|msg| serde_json::to_string(&msg)) {
                    Some(Ok(text)) => session.text(text).await.is_ok(),
                    _ => false,
                },
                text = super::next_text(&mut stream, &mut session) => text.is_some(),
                _ = ping.tick() => session.ping(b"").await.is_ok(),
                () = &mut end => false,
            };
            if !alive {
                break;
            }
        }
        let _ = session.close(None).await;
    }

    pub(super) async fn decline(
        state: web::Data<State>,
        req: HttpRequest,
        body: web::Json<DeclineCall>,
    ) -> HttpResponse {
        let user = match state.resolve.resolve(remote_user(&req)) {
            Ok(user) => user,
            Err(refusal) => return refused(refusal),
        };
        let call = match CallId::parse(&body.call) {
            Ok(call) => call,
            Err(refusal) => return refused(refusal),
        };
        match state.commands.send(Command::Decline { call, user }).await {
            Ok(()) => HttpResponse::NoContent().finish(),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// Ring the room `asked` names about `call`, beside the answer to its
    /// caller: the homeserver is asked how to introduce it first.
    pub(super) fn announce(state: &State, call: CallId, caller: &UserId, asked: CreateCall) {
        let (rooms, commands) = (state.rooms.clone(), state.commands.clone());
        let caller = caller.clone();
        actix_web::rt::spawn(async move {
            let sign = web::block(move || rooms.sign(&asked.room, &caller, &asked.token)).await;
            match sign {
                Ok(Ok(Some(sign))) => {
                    let _ = commands.send(Command::Ring { call, sign }).await;
                }
                Ok(Ok(None)) => {}
                Ok(Err(refusal)) => tracing::warn!("a call does not ring: {}", refusal.code()),
                Err(_) => tracing::warn!("a call does not ring: the box is busy"),
            }
        });
    }
}
