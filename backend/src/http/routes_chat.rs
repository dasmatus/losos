//! Terminal access, the first-run claim, LosOS Chat and LosOS Tag.

use super::{chat_sso, super_duper_secure, together::Together, Api, Routes};
use crate::http::access::call::TerminalCall;
use crate::http::access::tokens::AccessTokens;
use crate::http::access::view::AccessView;
use crate::http::chat::authz::ChatAuthz;
use crate::http::chat::contacts::ContactPicker;
use crate::http::chat::git_room::GitRoom;
use crate::http::chat::office_comment::OfficeComment;
use crate::http::chat::office_sync::OfficeSync;
use crate::http::chat::session::ChatSession;
use crate::http::claim::take::Claim;
use crate::http::search::unified::UnifiedSearch;
use crate::http::tag::asks::TagAsks;
use crate::http::tag::reader::TagReader;
use crate::http::tag::settings::TagSettings;
use crate::http::tag::suggest::TagSuggest;
use actix_web::web;
use actix_web::HttpRequest;

impl Routes {
    /// Terminal access, the claim, LosOS Chat and LosOS Tag.
    pub(super) fn chat(cfg: &mut web::ServiceConfig) {
        cfg
            // The web UI's side of terminal access (crate::access):
            // Bearer-authed like every route above.
            .route("/api/access", web::get().to(AccessView::get_access))
            .route(
                "/api/access/tokens",
                web::post().to(AccessTokens::post_access_token),
            )
            .route(
                "/api/access/tokens/revoke",
                web::post().to(AccessTokens::post_access_revoke),
            )
            // The terminal's side: no Bearer, by nature. The host key is
            // public, and a call carries its own two credentials inside
            // the envelope (crate::access, docs/terminal-access.md).
            .route(
                "/api/access/host-key",
                web::get().to(AccessView::get_access_host_key),
            )
            .route(
                "/api/access/call",
                web::post().to(TerminalCall::post_access_call),
            )
            // The unauthenticated routes besides /api/health. These two
            // are first-run only: the state read is a single bit, and
            // the claim refuses once the box has an owner.
            .route("/api/setup/claim", web::get().to(Claim::get_claim_state))
            .route("/api/setup/claim", web::post().to(Claim::post_claim))
            // Asked by nginx alone, never proxied to a client
            // (crate::cloud_share, modules/identity.nix).
            .route(
                "/internal/cloud-share",
                web::get().to(ChatAuthz::get_cloud_share),
            )
            .route("/api/chat", web::get().to(ChatSession::get_chat))
            .configure(super_duper_secure::SecureChat::routes)
            .configure(Together::routes)
            .route(
                "/api/chat/session",
                web::post().to(ChatSession::post_chat_session),
            )
            .route(
                "/api/chat/sso",
                web::get().to(chat_sso::SingleSignOn::start),
            )
            .route(
                "/api/chat/people",
                web::get().to(ChatSession::get_chat_people),
            )
            .route(
                "/api/chat/openid",
                web::post().to(ChatSession::post_chat_openid),
            )
            .route(
                "/api/chat/git-room",
                web::post().to(GitRoom::post_chat_git_room),
            )
            .route(
                "/api/chat/office-room",
                web::post().to(OfficeSync::post_chat_office_room),
            )
            .route(
                "/api/chat/office-room/sync",
                web::post().to(OfficeSync::post_chat_office_room_sync),
            )
            .route(
                "/api/chat/office-comment",
                web::post().to(OfficeComment::post_chat_office_comment),
            )
            .route(
                "/api/contacts/suggest",
                web::get().to(ContactPicker::get_contacts_suggest),
            )
            .route(
                "/internal/chat/authz",
                web::get().to(ChatAuthz::get_chat_authz),
            )
            .route(
                "/internal/chat/cas/proxyValidate",
                web::get().to(|api: web::Data<Api>, req: HttpRequest| async move {
                    chat_sso::SingleSignOn::check_ticket(&api, &req)
                }),
            )
            .route("/api/tag", web::get().to(TagReader::get_tag))
            .route("/api/tag/areas", web::post().to(TagSettings::post_tag_area))
            .configure(super::tag_assistant::Saving::routes)
            .route(
                "/api/tag/skills",
                web::post().to(TagSettings::post_tag_skill),
            )
            .route(
                "/api/tag/skills/{slug}",
                web::delete().to(TagSettings::delete_tag_skill),
            )
            .route(
                "/api/tag/clearance",
                web::post().to(TagSettings::post_tag_clearance),
            )
            .route("/api/search", web::get().to(UnifiedSearch::get_search))
            .route("/api/tag/ask", web::post().to(TagAsks::post_tag_ask))
            .route("/api/tag/asks/{id}", web::get().to(TagAsks::get_tag_ask))
            .route(
                "/api/tag/asks/{id}",
                web::delete().to(TagAsks::delete_tag_ask),
            )
            .route(
                "/api/tag/suggest",
                web::get().to(TagSuggest::get_tag_suggest),
            );
    }
}
