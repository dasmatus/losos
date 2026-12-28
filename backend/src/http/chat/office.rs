//! The chat room of a LosOS Office document, and who may be in it.

use crate::http::chat::office_sync::OfficeSync;
use crate::http::Api;
use actix_web::http::StatusCode;

/// The chat room of a LosOS Office document, and who may be in it.
pub(in crate::http) struct OfficeRoom;

impl OfficeRoom {
    pub(in crate::http) fn office_error(error: &crate::chat::ChatError) -> (StatusCode, String) {
        (
            StatusCode::from_u16(error.status()).unwrap_or(StatusCode::BAD_GATEWAY),
            error.to_string(),
        )
    }

    /// The Matrix ID of the box owner, who makes a document's room and can
    /// change its membership. A box without an owner yet is `notshared`.
    pub(in crate::http) fn office_owner_id(api: &Api) -> Result<String, (StatusCode, String)> {
        use crate::losos::Losos;
        let owner = api
            .backend
            .serialized(Losos::load_state)
            .ok()
            .and_then(crate::model::State::into_owner)
            .unwrap_or_else(|| crate::app_names::OWNER_ACCOUNT.to_string());
        api.chat.user_id(&owner).map_err(|e| Self::office_error(&e))
    }

    /// Keep a stale mesh share from bringing back someone who was removed from
    /// this box. Remote people on other boxes stay: only LosOS Login knows who
    /// still exists here. A failed people read changes nothing.
    pub(in crate::http) fn office_want(
        api: &Api,
        owner: &str,
        members: &std::collections::BTreeSet<String>,
    ) -> std::collections::BTreeSet<String> {
        let server = api.chat.server_name().unwrap_or_default();
        let bot = api
            .chat
            .user_id(crate::office_rooms::OFFICE_BOT)
            .unwrap_or_default();
        let locals = api.people.list().ok().map(|all| {
            all.into_iter()
                .map(|p| p.name().clone())
                .collect::<std::collections::BTreeSet<_>>()
        });
        members
            .iter()
            .filter(|id| {
                if id.as_str() == owner || id.as_str() == bot.as_str() {
                    return true;
                }
                let Some((local, host)) = id
                    .as_str()
                    .strip_prefix('@')
                    .and_then(|id| id.split_once(':'))
                else {
                    return true;
                };
                if host != server {
                    return true;
                }
                locals.as_ref().is_none_or(|names| names.contains(local))
            })
            .cloned()
            .collect()
    }

    fn office_access(
        api: &Api,
        file_id: i64,
    ) -> Result<(String, std::collections::BTreeSet<String>), (StatusCode, String)> {
        let owner = Self::office_owner_id(api)?;
        let server = api.chat.server_name().unwrap_or_default();
        crate::office_rooms::access(file_id, &owner, server).map_err(|e| {
            tracing::warn!(error = ?e, file_id, "a document's access could not be read");
            (
                StatusCode::NOT_FOUND,
                "No such document is kept on this box.".to_string(),
            )
        })
    }

    /// Make the room of a document the caller may see, or give back the one
    /// lososd made before. Its members are the people with access right now.
    pub(in crate::http) fn office_room_for(
        api: &Api,
        person: &crate::people::Person,
        file_id: i64,
    ) -> Result<(String, String, std::collections::BTreeSet<String>), (StatusCode, String)> {
        if !api.chat.live() {
            return Err(Self::office_error(&crate::chat::ChatError::Off));
        }
        let owner = Self::office_owner_id(api)?;
        let (name, members) = Self::office_access(api, file_id)?;
        let want = Self::office_want(api, &owner, &members);
        let caller = api
            .chat
            .user_id(person.name())
            .map_err(|e| Self::office_error(&e))?;
        if !members.contains(&caller) {
            return Err((
                StatusCode::FORBIDDEN,
                "You do not have access to this document.".to_string(),
            ));
        }
        let room = if let Some(room) = api.office_rooms.get(file_id) {
            room
        } else {
            let invite = want
                .iter()
                .filter(|id| *id != &owner)
                .cloned()
                .collect::<Vec<_>>();
            let made = api
                .chat
                .office_room(&owner, &name, &format!("LosOS Office: {name}"), &invite)
                .map_err(|e| Self::office_error(&e))?;
            api.office_rooms.set(file_id, &made).map_err(|e| {
                tracing::warn!(error = ?e, "the chat room of a document was not kept");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "The room was made but could not be kept.".to_string(),
                )
            })?;
            made
        };
        OfficeSync::office_sync_room(api, &room, &owner, &want)?;
        Ok((room, name, want))
    }
}
