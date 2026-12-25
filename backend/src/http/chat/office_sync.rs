//! Keeping documents' rooms to the people who can open them.

use crate::http::chat::office::OfficeRoom;
use crate::http::chat::session::ChatSession;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Keeping documents' rooms to the people who can open them.
pub(in crate::http) struct OfficeSync;

impl OfficeSync {
    /// Invite whoever has gained access and kick whoever has lost it. LosOS
    /// Office's account and the room's maker stay: they are not document access.
    pub(in crate::http) fn office_sync_room(
        api: &Api,
        room: &str,
        owner: &str,
        want: &std::collections::BTreeSet<String>,
    ) -> Result<(), (StatusCode, String)> {
        let bot = api
            .chat
            .user_id(crate::office_rooms::OFFICE_BOT)
            .unwrap_or_default();
        let have = api
            .chat
            .office_members(room, owner)
            .map_err(|e| OfficeRoom::office_error(&e))?;
        for member in want.difference(&have) {
            api.chat
                .office_member(room, owner, member, false)
                .map_err(|e| OfficeRoom::office_error(&e))?;
        }
        for member in have.difference(want) {
            if member == owner || member == &bot {
                continue;
            }
            api.chat
                .office_member(room, owner, member, true)
                .map_err(|e| OfficeRoom::office_error(&e))?;
        }
        Ok(())
    }

    /// Every document room follows its document's access again, after a share
    /// changes or a person is removed. A document that has gone from the store
    /// is left alone: its room stays for the messages already in it.
    pub(in crate::http) fn office_sync_all(api: &Api) -> Result<usize, (StatusCode, String)> {
        if !api.chat.live() {
            return Err(OfficeRoom::office_error(&crate::chat::ChatError::Off));
        }
        let owner = OfficeRoom::office_owner_id(api)?;
        let server = api.chat.server_name().unwrap_or_default();
        let mut synced = 0;
        for (file_id, room) in api.office_rooms.all() {
            let Ok((_, members)) = crate::office_rooms::access(file_id, &owner, server) else {
                tracing::warn!(file_id, "a document's room was left as it was");
                continue;
            };
            let want = OfficeRoom::office_want(api, &owner, &members);
            Self::office_sync_room(api, &room, &owner, &want)?;
            synced += 1;
        }
        Ok(synced)
    }

    /// A person is being removed from this box: take them out of every document
    /// room too, even if a stale share still names them. Their chat devices are
    /// signed out just before this runs (`post_person_remove`).
    pub(in crate::http) fn office_remove_person(
        api: &Api,
        name: &str,
    ) -> Result<usize, (StatusCode, String)> {
        if !api.chat.live() {
            return Err(OfficeRoom::office_error(&crate::chat::ChatError::Off));
        }
        let owner = OfficeRoom::office_owner_id(api)?;
        let who = api
            .chat
            .user_id(name)
            .map_err(|e| OfficeRoom::office_error(&e))?;
        let mut kicked = 0;
        for (_, room) in api.office_rooms.all() {
            let have = api
                .chat
                .office_members(&room, &owner)
                .map_err(|e| OfficeRoom::office_error(&e))?;
            if have.contains(&who) {
                api.chat
                    .office_member(&room, &owner, &who, true)
                    .map_err(|e| OfficeRoom::office_error(&e))?;
                kicked += 1;
            }
        }
        Ok(kicked)
    }

    /// `POST /api/chat/office-room` `{"fileId": 42}`: the document's room, made
    /// if this is the first comment in it. Anyone with access to the document
    /// gets the same room back.
    pub(in crate::http) async fn post_chat_office_room(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let person = match ChatSession::chat_person(&api, &req, "/api/chat/office-room", true) {
            Ok(p) => p,
            Err(refused) => return *refused,
        };
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        let Some(file_id) = doc.get("fileId").and_then(serde_json::Value::as_i64) else {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                r#"body must be JSON: {"fileId": 42}"#,
            );
        };
        let api = api.clone();
        match web::block(move || OfficeRoom::office_room_for(&api, &person, file_id)).await {
            Ok(Ok((room, name, _))) => {
                HttpResponse::Ok().json(serde_json::json!({ "room": room, "name": name }))
            }
            Ok(Err((status, message))) => Reply::err(status, &message),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// `POST /api/chat/office-room/sync`: follow up a share being granted,
    /// revoked or changed, or a person being removed, in every document room.
    pub(in crate::http) async fn post_chat_office_room_sync(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        if let Err(refused) =
            ChatSession::chat_person(&api, &req, "/api/chat/office-room/sync", true)
        {
            return *refused;
        }
        let api = api.clone();
        match web::block(move || Self::office_sync_all(&api)).await {
            Ok(Ok(synced)) => HttpResponse::Ok().json(serde_json::json!({ "synced": synced })),
            Ok(Err((status, message))) => Reply::err(status, &message),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }
}
