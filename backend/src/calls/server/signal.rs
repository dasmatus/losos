//! `GET /calls/api/ws` and `GET /calls/guest/ws`: one page's signalling, a
//! websocket speaking [`super::super::wire`].

use super::super::admit::{CallId, ParticipantId, Refusal, UserId};
use super::super::person::remote_user;
use super::super::sfu::{Command, Who};
use super::super::wire::{ClientMsg, ServerMsg};
use super::socket::PageSocket;
use super::State;
use actix_web::{web, HttpRequest, HttpResponse};
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};

/// A page's socket and the SFU it speaks to.
pub(super) struct Signal {
    page: PageSocket,
    state: Arc<State>,
}

/// A page in a call, and what the SFU says to it.
struct Seated {
    pid: ParticipantId,
    said: mpsc::UnboundedReceiver<ServerMsg>,
}

/// How a page's signalling ends.
enum Ending {
    /// It said `leave` and waits to hear whether it was the last one.
    Left,
    /// It closed, broke the protocol, or the SFU stopped.
    Gone,
}

impl Signal {
    pub(super) fn member(
        state: web::Data<State>,
        req: &HttpRequest,
        body: web::Payload,
    ) -> actix_web::Result<HttpResponse> {
        let user = state.resolve.resolve(remote_user(req));
        Self::open(state, req, body, Some(user))
    }

    /// A guest's socket gets no person from nginx, and takes none.
    pub(super) fn guest(
        state: web::Data<State>,
        req: &HttpRequest,
        body: web::Payload,
    ) -> actix_web::Result<HttpResponse> {
        Self::open(state, req, body, None)
    }

    fn open(
        state: web::Data<State>,
        req: &HttpRequest,
        body: web::Payload,
        user: Option<Result<UserId, Refusal>>,
    ) -> actix_web::Result<HttpResponse> {
        let (response, session, stream) = actix_ws::handle(req, body)?;
        let stream = stream
            .max_frame_size(ClientMsg::max_len())
            .aggregate_continuations()
            .max_continuation_size(ClientMsg::max_len());
        let signal = Signal {
            page: PageSocket::new(session, stream),
            state: state.into_inner(),
        };
        actix_web::rt::spawn(signal.run(user));
        Ok(response)
    }

    /// A join, then SDP both ways until either side goes.
    async fn run(mut self, user: Option<Result<UserId, Refusal>>) {
        if let Some(mut seated) = self.join(user).await {
            let pid = seated.pid;
            match self.talk(&mut seated).await {
                Ending::Left => self.leave(pid).await,
                Ending::Gone => {
                    let gone = Command::Leave { pid, reply: None };
                    let _ = self.state.commands.send(gone).await;
                }
            }
        }
        self.page.close().await;
    }

    async fn refuse(&mut self, code: &str) {
        let code = code.to_string();
        self.page.say(&ServerMsg::Error { code }).await;
    }

    /// The page's first message, and its place in the call. The page has
    /// heard why when it gets none.
    async fn join(&mut self, user: Option<Result<UserId, Refusal>>) -> Option<Seated> {
        let first = tokio::time::timeout(Who::within(), self.page.next_text());
        let first = first.await.ok()??;
        let (call, who) = match Who::from_first(&first, user) {
            Ok(joining) => joining,
            Err(refusal) => {
                self.refuse(refusal.code()).await;
                return None;
            }
        };
        let name = who.to_string();
        match self.sit(call, who).await? {
            Ok(seated) => {
                tracing::info!("{name} joined as p{}", seated.pid);
                Some(seated)
            }
            Err(refusal) => {
                self.refuse(refusal.code()).await;
                None
            }
        }
    }

    /// Asks the SFU for a place; `None` when its loop is gone.
    async fn sit(&self, call: CallId, who: Who) -> Option<Result<Seated, Refusal>> {
        let (out, said) = mpsc::unbounded_channel();
        let (reply, answer) = oneshot::channel();
        let join = Command::Join {
            call,
            who,
            out,
            reply,
        };
        self.state.commands.send(join).await.ok()?;
        let place = answer.await.ok()?;
        Some(place.map(|pid| Seated { pid, said }))
    }

    async fn talk(&mut self, seated: &mut Seated) -> Ending {
        loop {
            tokio::select! {
                msg = seated.said.recv() => {
                    let Some(msg) = msg else { return Ending::Gone };
                    let fatal = matches!(msg, ServerMsg::Error { .. });
                    if !self.page.say(&msg).await || fatal {
                        return Ending::Gone;
                    }
                }
                text = self.page.next_text() => {
                    let Some(text) = text else { return Ending::Gone };
                    if let Err(ending) = self.hear(seated.pid, &text).await {
                        return ending;
                    }
                }
            }
        }
    }

    /// Hands one message of the page to the SFU.
    async fn hear(&mut self, pid: ParticipantId, text: &str) -> Result<(), Ending> {
        let command = match serde_json::from_str(text) {
            Ok(ClientMsg::Offer { sdp }) => Command::Offer { pid, sdp },
            Ok(ClientMsg::Answer { sdp }) => Command::Answer { pid, sdp },
            Ok(ClientMsg::Relay { to, body }) => Command::Relay {
                from: pid,
                to,
                body,
            },
            Ok(ClientMsg::Screen { on }) => Command::Screen { pid, on },
            Ok(ClientMsg::Leave) => return Err(Ending::Left),
            Ok(ClientMsg::Join { .. } | ClientMsg::Guest { .. }) | Err(_) => {
                self.refuse("badMessage").await;
                return Err(Ending::Gone);
            }
        };
        let sent = self.state.commands.send(command).await;
        sent.map_err(|_| Ending::Gone)
    }

    /// Leaves, and tells the page whether nobody of the room is left.
    async fn leave(&mut self, pid: ParticipantId) {
        let (reply, last) = oneshot::channel();
        let reply = Some(reply);
        let asked = self.state.commands.send(Command::Leave { pid, reply });
        if asked.await.is_ok() {
            if let Ok(last) = last.await {
                self.page.say(&ServerMsg::Left { last }).await;
            }
        }
    }
}
