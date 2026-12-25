//! What happened to the issues a person follows.

use super::{base, caller, person};
use crate::forge::api::Answer;
use crate::forge::db::Permission;
use crate::forge::server::State;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::tracker::pages::Issues;
use serde::Deserialize;
use serde_json::json;
use std::future::ready;

#[derive(Deserialize, Default)]
#[serde(default)]
struct ReadMark {
    /// Leave out for all of them.
    ids: Option<Vec<i64>>,
    /// `false` marks them unread again.
    read: Option<bool>,
}

/// The routes of a person's inbox.
pub(super) struct Inbox;

impl Inbox {
    pub(super) fn routes(scope: actix_web::Scope) -> actix_web::Scope {
        scope
            .route(
                "/tracker/inbox",
                web::get().to(|req, state| ready(Self::list(&req, &state))),
            )
            .route(
                "/tracker/inbox/read",
                web::post().to(|req, body, state| ready(Self::mark(&req, &body, &state))),
            )
    }

    fn list(req: &HttpRequest, state: &web::Data<State>) -> Answer {
        let c = caller(req, state, false)?;
        let u = person(&c)?;
        let base = base(state);
        let mut items = Vec::new();
        for item in state.store().inbox(u.id(), 200)? {
            // An issue of a project the person lost sight of is left out.
            let Some(t) = state.store().ticket_by_id(item.ticket_id())? else {
                continue;
            };
            let Some(p) = state.store().project_by_id(t.project_id())? else {
                continue;
            };
            if state.store().project_permission(&c, &p)? < Permission::Read {
                continue;
            }
            items.push(Issues::new(&base).inbox(&item, &t));
        }
        Ok(HttpResponse::Ok()
            .json(json!({ "items": items, "unread": state.store().unread(u.id())? })))
    }

    fn mark(req: &HttpRequest, body: &web::Json<ReadMark>, state: &web::Data<State>) -> Answer {
        let c = caller(req, state, false)?;
        let u = person(&c)?;
        state
            .store()
            .mark_read(u.id(), body.ids.as_deref(), body.read.unwrap_or(true))?;
        Ok(HttpResponse::Ok().json(json!({ "unread": state.store().unread(u.id())? })))
    }
}
