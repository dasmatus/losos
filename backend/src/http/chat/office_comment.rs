//! A document's comments, posted in its room.

use crate::http::chat::office::OfficeRoom;
use crate::http::chat::session::ChatSession;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// A document's comments, posted in its room.
pub(in crate::http) struct OfficeComment;

impl OfficeComment {
    /// `POST /api/chat/office-comment`: post a comment on a marked sentence as
    /// LosOS Office's account. The mark's id travels with the event as its
    /// anchor, so a link opens the sentence even after other edits.
    pub(in crate::http) async fn post_chat_office_comment(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let person = match ChatSession::chat_person(&api, &req, "/api/chat/office-comment", true) {
            Ok(p) => p,
            Err(refused) => return *refused,
        };
        let Ok(mut comment) = serde_json::from_slice::<crate::office_rooms::Comment>(&body) else {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                r#"body must be JSON: {"fileId": 42, "anchor": "...", "quote": "...", "text": "..."}"#,
            );
        };
        if !comment.complete() {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                "a comment needs a mark id, the text it is on and what it says",
            );
        }
        comment.sign(person.display_name(), person.name());
        let api = api.clone();
        match web::block(move || Self::office_comment(&api, &person, comment)).await {
            Ok(Ok(posted)) => HttpResponse::Ok().json(posted),
            Ok(Err((status, message))) => Reply::err(status, &message),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    fn office_comment(
        api: &Api,
        person: &crate::people::Person,
        mut comment: crate::office_rooms::Comment,
    ) -> Result<serde_json::Value, (StatusCode, String)> {
        let (room, name, _) = OfficeRoom::office_room_for(api, person, comment.file_id())?;
        comment.set_name(name);
        let server = api.chat.server_name().unwrap_or_default();
        let link = comment.permalink(&format!("https://{server}"));
        let event = api
            .chat
            .office_event(
                &room,
                crate::office_rooms::COMMENT_EVENT,
                &comment.event(&link),
            )
            .map_err(|e| OfficeRoom::office_error(&e))?;
        Ok(serde_json::json!({
            "room": room,
            "eventId": event,
            "permalink": link,
        }))
    }
}
