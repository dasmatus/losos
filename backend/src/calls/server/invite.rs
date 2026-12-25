//! A guest link into a call.

use super::super::admit::{CallId, Refusal};
use super::super::sfu::Command;
use super::super::wire::CreateInvite;
use super::graph::{Caller, Refused};
use super::Minted;
use serde_json::{json, Value};
use tokio::sync::oneshot;

impl Caller {
    /// The SFU opens the call to the invite, then the edge makes the link.
    pub(super) async fn invite(&self, asked: CreateInvite) -> Result<Value, Refused> {
        let edge = self.state().edge.clone().ok_or(Refusal::NoEdge)?;
        let call = CallId::parse(asked.call())?;
        let invite = Minted::hex().ok_or_else(Self::stopping)?;
        let (reply, answer) = oneshot::channel();
        let open = Command::Invite {
            call: call.clone(),
            pid: asked.into_pid(),
            user: self.user().clone(),
            invite: invite.clone(),
            reply,
        };
        let sent = self.state().commands.send(open).await;
        sent.map_err(|_| Self::stopping())?;
        answer.await.map_err(|_| Self::stopping())??;
        let url = edge.link(call.value(), &invite).await.map_err(|why| {
            tracing::warn!("the edge made no guest link: {why}");
            Refusal::NoEdge
        })?;
        tracing::info!(
            "{} made a guest link for call {}",
            self.user(),
            call.value()
        );
        Ok(json!({ "url": url }))
    }
}
