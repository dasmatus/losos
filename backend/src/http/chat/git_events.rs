//! What happens in LosOS Repos, told in its chat rooms.

use crate::http::Api;
use actix_web::web;

/// What happens in LosOS Repos, told in its chat rooms.
pub(in crate::http) struct GitEvents;

impl GitEvents {
    /// Take LosOS Repos's events and post those of a repository with a room
    /// there (`crate::repos_rooms`). Only where chat runs and `modules/chat.nix`
    /// names the socket.
    pub(in crate::http) fn listen_for_git_events(api: &web::Data<Api>) {
        let Some(path) = std::env::var_os("LOSOS_REPOS_CHAT_EVENTS_SOCKET")
            .or_else(|| std::env::var_os("LOSOS_GIT_CHAT_EVENTS_SOCKET"))
        else {
            return;
        };
        if !api.chat.live() {
            return;
        }
        let api = api.clone();
        let started = crate::repos_rooms::listen(std::path::Path::new(&path), move |event| {
            Self::git_event(&api, &event);
        });
        if let Err(e) = started {
            tracing::warn!(error = ?e, "LosOS Repos's events will not reach chat rooms");
        }
    }

    fn git_event(api: &Api, event: &serde_json::Value) {
        let text = |k: &str| {
            event
                .get(k)
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
        };
        let room = text("chatRoom");
        if room.is_empty()
            || api.repos_rooms.get(text("owner"), text("repo")).as_deref() != Some(room)
        {
            return;
        }
        let Some(server) = api.chat.server_name() else {
            return;
        };
        let owner = api
            .people
            .list()
            .ok()
            .and_then(|all| {
                all.into_iter()
                    .find(|p| p.groups().iter().any(|g| g == crate::people::OWNER))
            })
            .map_or_default(|p| format!("@{}:{server}", p.name()));
        let Some(notice) = crate::repos_rooms::Rooms::notice(event, server, &owner) else {
            return;
        };
        if let Err(e) = api.chat.git_notice(room, &notice) {
            tracing::warn!(error = %e, room, "a LosOS Repos notice was not posted");
        }
    }
}
