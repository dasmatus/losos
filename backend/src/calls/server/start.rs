//! Starting a room's call.

use super::super::admit::{CallId, Refusal};
use super::super::sfu::Command;
use super::super::wire::CreateCall;
use super::graph::{Caller, Refused};
use super::rings::RingPages;
use super::Minted;
use actix_web::web;
use serde_json::{json, Value};
use tokio::sync::oneshot;

impl Caller {
    /// The room's call, made when it has none: a room holds one at a time.
    /// Only for someone the homeserver says is in the room.
    pub(super) async fn start(&self, asked: CreateCall) -> Result<Value, Refused> {
        let id = Minted::hex().map(CallId::new).ok_or_else(Self::stopping)?;
        // The room's members, as the homeserver names them to this person:
        // someone signed in to the box but not in the room gets no call.
        let (rooms, room, person, token) = (
            self.state().rooms.clone(),
            asked.room().clone(),
            self.user().clone(),
            asked.token().clone(),
        );
        let invited = web::block(move || rooms.joined(&room, &person, &token))
            .await
            .map_err(|_| Refusal::HomeserverDown)??;
        let (reply, answer) = oneshot::channel();
        let create = Command::Create {
            id,
            creator: self.user().clone(),
            room: asked.room().clone(),
            invited,
            video: asked.video(),
            reply,
        };
        let sent = self.state().commands.send(create).await;
        sent.map_err(|_| Self::stopping())?;
        let (call, created) = answer.await.map_err(|_| Self::stopping())??;
        let creator = self.user();
        if created {
            tracing::info!("{creator} started call {}", call.value());
            RingPages::announce(self.state(), call.clone(), creator, asked);
        } else {
            tracing::info!(
                "{creator} asked for call {}, which their room has",
                call.value()
            );
        }
        Ok(json!({ "call": call.value(), "created": created }))
    }
}
