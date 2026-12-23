//! `POST /calls/api/invites`: a guest link into a call.

use super::super::admit::{CallId, Refusal};
use super::super::person::remote_user;
use super::super::sfu::Command;
use super::super::wire::CreateInvite;
use super::{random_hex, refused, State};
use actix_web::{web, HttpRequest, HttpResponse};
use tokio::sync::oneshot;

/// The handler of `POST /calls/api/invites`.
pub(super) struct Invites;

impl Invites {
    /// A guest link for a call: the SFU opens the call to the invite, then
    /// asks the edge for the link.
    pub(super) async fn make(
        state: web::Data<State>,
        req: HttpRequest,
        body: web::Json<CreateInvite>,
    ) -> HttpResponse {
        let body = body.into_inner();
        let Some(edge) = state.edge.clone() else {
            return refused(Refusal::NoEdge);
        };
        let call = match CallId::parse(&body.call) {
            Ok(c) => c,
            Err(r) => return refused(r),
        };
        let user = match state.resolve.resolve(remote_user(&req)) {
            Ok(u) => u,
            Err(r) => return refused(r),
        };
        let Some(invite) = random_hex() else {
            return HttpResponse::InternalServerError().finish();
        };
        let (reply, answer) = oneshot::channel();
        let cmd = Command::Invite {
            call: call.clone(),
            pid: body.pid,
            user: user.clone(),
            invite: invite.clone(),
            reply,
        };
        if state.commands.send(cmd).await.is_err() {
            return HttpResponse::ServiceUnavailable().finish();
        }
        match answer.await {
            Ok(Ok(())) => {}
            Ok(Err(r)) => return refused(r),
            Err(_) => return HttpResponse::ServiceUnavailable().finish(),
        }
        match edge.link(&call.0, &invite).await {
            Ok(url) => {
                tracing::info!("{user} made a guest link for call {}", call.0);
                HttpResponse::Ok().json(serde_json::json!({ "url": url }))
            }
            Err(e) => {
                tracing::warn!("the edge made no guest link: {e}");
                refused(Refusal::NoEdge)
            }
        }
    }
}
