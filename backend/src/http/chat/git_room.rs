//! The chat room of a repository.

use crate::http::chat::session::ChatSession;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// The chat room of a repository.
pub(in crate::http) struct GitRoom;

impl GitRoom {
    /// `POST /api/chat/git-room` `{"owner": "...", "repo": "..."}`: give a
    /// LosOS Repos repository a chat room (`crate::repos_rooms`). Only an
    /// administrator of the repository, asked of LosOS Repos as that person. A
    /// repository that has its room gets the same one back.
    pub(in crate::http) async fn post_chat_git_room(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let person = match ChatSession::chat_person(&api, &req, "/api/chat/git-room", true) {
            Ok(p) => p,
            Err(refused) => return *refused,
        };
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        let field = |k: &str| {
            doc.get(k)
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string()
        };
        let (owner, repo) = (field("owner"), field("repo"));
        let plain = losos_forge_core::rooms::RoomNames::is_plain;
        if !plain(&owner) || !plain(&repo) {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                r#"body must be JSON: {"owner": "...", "repo": "..."}"#,
            );
        }
        if !api.chat.live() {
            return ChatSession::chat_refused(&crate::chat::ChatError::Off);
        }
        let api = api.clone();
        let made = web::block(move || Self::git_room(&api, &person, &owner, &repo)).await;
        match made {
            Ok(Ok(room)) => HttpResponse::Ok().json(serde_json::json!({ "room": room })),
            Ok(Err((status, message))) => Reply::err(status, &message),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    fn git_room(
        api: &Api,
        person: &crate::people::Person,
        owner: &str,
        repo: &str,
    ) -> Result<String, (StatusCode, String)> {
        use crate::config_repo::{Answer, GitOp};
        use crate::losos::Losos;
        let login = if person.groups().iter().any(|g| g == crate::people::OWNER) {
            crate::app_names::OWNER_ACCOUNT.to_string()
        } else {
            person.name().clone()
        };
        let not_up = |e: anyhow::Error| {
            tracing::warn!(error = ?e, "LosOS Repos for a chat room");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "LosOS Repos is not answering; try again in a moment.".to_string(),
            )
        };
        let mut backend = api.backend.clone();
        let (status, body) = backend
            .git_request(&GitOp::RepoAs {
                login: login.clone(),
                owner: owner.to_string(),
                name: repo.to_string(),
            })
            .map_err(not_up)?;
        let doc = match Answer::read(status, &body) {
            Answer::Ok(doc) => doc,
            Answer::Missing => {
                return Err((StatusCode::NOT_FOUND, "No such repository.".to_string()));
            }
            Answer::Exists | Answer::Refused { .. } => {
                return Err((
                    StatusCode::BAD_GATEWAY,
                    format!("LosOS Repos answered {status}."),
                ));
            }
        };
        if doc["permissions"]["admin"] != serde_json::json!(true) {
            return Err((
                StatusCode::FORBIDDEN,
                "Only an administrator of the repository can give it a chat room.".to_string(),
            ));
        }
        let linked = doc["chat_room"].as_str().unwrap_or("");
        let room = match api.repos_rooms.get(owner, repo) {
            Some(room) if room == linked => return Ok(room),
            // Made before, unlinked since: link the same room again.
            Some(room) => room,
            None => {
                let server = api.chat.server_name().unwrap_or_default();
                let made = api.chat.git_room(
                    person,
                    &crate::chat::RepoRoom::build()
                        .name(repo.to_string())
                        .url(format!("https://{server}/repos/{owner}/{repo}"))
                        .public(doc["visibility"] == "public")
                        .done(),
                );
                let room = made.map_err(|e| {
                    (
                        StatusCode::from_u16(e.status()).unwrap_or(StatusCode::BAD_GATEWAY),
                        e.to_string(),
                    )
                })?;
                api.repos_rooms.set(owner, repo, &room).map_err(|e| {
                    tracing::warn!(error = ?e, "the chat room of a repository was not kept");
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "The room was made but could not be kept.".to_string(),
                    )
                })?;
                room
            }
        };
        let (status, body) = backend
            .git_request(&GitOp::SetChatRoom {
                login,
                owner: owner.to_string(),
                name: repo.to_string(),
                room: room.clone(),
            })
            .map_err(not_up)?;
        match Answer::read(status, &body) {
            Answer::Ok(_) => Ok(room),
            _ => Err((
                StatusCode::BAD_GATEWAY,
                format!("LosOS Repos would not link the room ({status})."),
            )),
        }
    }
}
