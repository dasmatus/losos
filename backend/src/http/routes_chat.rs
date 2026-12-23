//! Terminal access, the first-run claim, LosOS Chat and LosOS Tag.

use super::{
    chat_sso, delete_tag_ask, delete_tag_skill, get_access, get_access_host_key, get_chat,
    get_chat_authz, get_chat_people, get_claim_state, get_cloud_share, get_contacts_suggest,
    get_search, get_tag, get_tag_ask, get_tag_suggest, post_access_call, post_access_revoke,
    post_access_token, post_chat_git_room, post_chat_office_comment, post_chat_office_room,
    post_chat_office_room_sync, post_chat_openid, post_chat_session, post_claim, post_tag_area,
    post_tag_ask, post_tag_clearance, post_tag_skill, super_duper_secure, together::Together, Api,
    Routes,
};
use actix_web::web;
use actix_web::HttpRequest;

impl Routes {
    /// Terminal access, the claim, LosOS Chat and LosOS Tag.
    pub(super) fn chat(cfg: &mut web::ServiceConfig) {
        cfg
            // The web UI's side of terminal access (crate::access):
            // Bearer-authed like every route above.
            .route("/api/access", web::get().to(get_access))
            .route("/api/access/tokens", web::post().to(post_access_token))
            .route(
                "/api/access/tokens/revoke",
                web::post().to(post_access_revoke),
            )
            // The terminal's side: no Bearer, by nature. The host key is
            // public, and a call carries its own two credentials inside
            // the envelope (crate::access, docs/terminal-access.md).
            .route("/api/access/host-key", web::get().to(get_access_host_key))
            .route("/api/access/call", web::post().to(post_access_call))
            // The unauthenticated routes besides /api/health. These two
            // are first-run only: the state read is a single bit, and
            // the claim refuses once the box has an owner.
            .route("/api/setup/claim", web::get().to(get_claim_state))
            .route("/api/setup/claim", web::post().to(post_claim))
            // Asked by nginx alone, never proxied to a client
            // (crate::cloud_share, modules/identity.nix).
            .route("/internal/cloud-share", web::get().to(get_cloud_share))
            .route("/api/chat", web::get().to(get_chat))
            .configure(super_duper_secure::SecureChat::routes)
            .configure(Together::routes)
            .route("/api/chat/session", web::post().to(post_chat_session))
            .route(
                "/api/chat/sso",
                web::get().to(chat_sso::SingleSignOn::start),
            )
            .route("/api/chat/people", web::get().to(get_chat_people))
            .route("/api/chat/openid", web::post().to(post_chat_openid))
            .route("/api/chat/git-room", web::post().to(post_chat_git_room))
            .route(
                "/api/chat/office-room",
                web::post().to(post_chat_office_room),
            )
            .route(
                "/api/chat/office-room/sync",
                web::post().to(post_chat_office_room_sync),
            )
            .route(
                "/api/chat/office-comment",
                web::post().to(post_chat_office_comment),
            )
            .route("/api/contacts/suggest", web::get().to(get_contacts_suggest))
            .route("/internal/chat/authz", web::get().to(get_chat_authz))
            .route(
                "/internal/chat/cas/proxyValidate",
                web::get().to(|api: web::Data<Api>, req: HttpRequest| async move {
                    chat_sso::SingleSignOn::check_ticket(&api, &req)
                }),
            )
            .route("/api/tag", web::get().to(get_tag))
            .route("/api/tag/areas", web::post().to(post_tag_area))
            .route(
                "/api/tag/assistants",
                web::post().to(super::tag_assistant::Saving::post),
            )
            .route("/api/tag/skills", web::post().to(post_tag_skill))
            .route("/api/tag/skills/{slug}", web::delete().to(delete_tag_skill))
            .route("/api/tag/clearance", web::post().to(post_tag_clearance))
            .route("/api/search", web::get().to(get_search))
            .route("/api/tag/ask", web::post().to(post_tag_ask))
            .route("/api/tag/asks/{id}", web::get().to(get_tag_ask))
            .route("/api/tag/asks/{id}", web::delete().to(delete_tag_ask))
            .route("/api/tag/suggest", web::get().to(get_tag_suggest));
    }
}
