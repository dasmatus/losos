//! The box's health, the add-on store and LosOS Mail.

use super::store_catalogue::StoreCatalogue;
use super::{
    delete_mail_keys, delete_mail_message, delete_store_installed, delete_store_share,
    find_mail_keys, get_mail, get_mail_attachment, get_mail_html, get_mail_keys, get_mail_message,
    get_mail_messages, get_mail_raw, get_store_installed, get_store_share, get_store_shares,
    get_store_templates, health, post_mail_message, post_mail_send, post_store_install,
    post_store_share, put_mail_keys, Routes,
};
use actix_web::web;

mod agents;
pub(super) mod graph;

impl Routes {
    /// Health, the add-on store and LosOS Mail.
    pub(super) fn store(cfg: &mut web::ServiceConfig) {
        agents::AgentTools::routes(cfg);
        graph::GraphRoute::routes(cfg);
        cfg.route("/api/health", web::get().to(health))
            .route(
                "/api/store/mcps",
                web::get().to(StoreCatalogue::answer(StoreCatalogue::mcps)),
            )
            .route(
                "/api/store/services",
                web::get().to(StoreCatalogue::answer(StoreCatalogue::services)),
            )
            .route(
                "/api/store/skills",
                web::get().to(StoreCatalogue::answer(StoreCatalogue::skills)),
            )
            .route("/api/store/templates", web::get().to(get_store_templates))
            .route("/api/store/installed", web::get().to(get_store_installed))
            .route("/api/store/install", web::post().to(post_store_install))
            .route(
                "/api/store/installed/{id}",
                web::delete().to(delete_store_installed),
            )
            .route("/api/store/share", web::post().to(post_store_share))
            .route("/api/store/shares", web::get().to(get_store_shares))
            .route("/api/store/share/{token}", web::get().to(get_store_share))
            .route(
                "/api/store/share/{token}",
                web::delete().to(delete_store_share),
            )
            .route("/api/mail", web::get().to(get_mail))
            // A message carries its attachments, so this one route takes
            // more than the cap above.
            .service(
                web::resource("/api/mail/send")
                    .app_data(web::PayloadConfig::new(
                        crate::mail::Limit::SendBytes.value(),
                    ))
                    .route(web::post().to(post_mail_send)),
            )
            .route("/api/mail/messages", web::get().to(get_mail_messages))
            .route("/api/mail/messages/{id}", web::get().to(get_mail_message))
            .route("/api/mail/messages/{id}", web::post().to(post_mail_message))
            .route(
                "/api/mail/messages/{id}",
                web::delete().to(delete_mail_message),
            )
            .route("/api/mail/messages/{id}/html", web::get().to(get_mail_html))
            .route("/api/mail/messages/{id}/raw", web::get().to(get_mail_raw))
            .route("/api/mail/keys", web::get().to(get_mail_keys))
            .route("/api/mail/keys", web::put().to(put_mail_keys))
            .route("/api/mail/keys", web::delete().to(delete_mail_keys))
            .route("/api/mail/keys/find", web::get().to(find_mail_keys))
            .route(
                "/api/mail/attachments/{blob}",
                web::get().to(get_mail_attachment),
            );
    }
}
