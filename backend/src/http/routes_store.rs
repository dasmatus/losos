//! The box's health, the add-on store and LosOS Mail.

use super::store_catalogue::StoreCatalogue;
use super::Routes;
use crate::http::mail::files::MailFiles;
use crate::http::mail::html::MailHtml;
use crate::http::mail::keys::MailKeys;
use crate::http::mail::read::MailRead;
use crate::http::mail::write::MailWrite;
use crate::http::service_compose::ServiceCompose;
use crate::http::store_routes::StoreRoutes;
use crate::http::system::state::BoxState;
use actix_web::web;

mod agents;
pub(super) mod graph;

impl Routes {
    /// Health, the add-on store and LosOS Mail.
    pub(super) fn store(cfg: &mut web::ServiceConfig) {
        agents::AgentTools::routes(cfg);
        graph::GraphRoute::routes(cfg);
        ServiceCompose::routes(cfg);
        cfg.route("/api/health", web::get().to(BoxState::health))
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
            .route(
                "/api/store/templates",
                web::get().to(StoreRoutes::get_store_templates),
            )
            .route(
                "/api/store/installed",
                web::get().to(StoreRoutes::get_store_installed),
            )
            .route(
                "/api/store/install",
                web::post().to(StoreRoutes::post_store_install),
            )
            .route(
                "/api/store/installed/{id}",
                web::delete().to(StoreRoutes::delete_store_installed),
            )
            .route(
                "/api/store/share",
                web::post().to(StoreRoutes::post_store_share),
            )
            .route(
                "/api/store/shares",
                web::get().to(StoreRoutes::get_store_shares),
            )
            .route(
                "/api/store/share/{token}",
                web::get().to(StoreRoutes::get_store_share),
            )
            .route(
                "/api/store/share/{token}",
                web::delete().to(StoreRoutes::delete_store_share),
            )
            .route("/api/mail", web::get().to(MailRead::get_mail))
            // A message carries its attachments, so this one route takes
            // more than the cap above.
            .service(
                web::resource("/api/mail/send")
                    .app_data(web::PayloadConfig::new(
                        crate::mail::Limit::SendBytes.value(),
                    ))
                    .route(web::post().to(MailWrite::post_mail_send)),
            )
            .route(
                "/api/mail/messages",
                web::get().to(MailRead::get_mail_messages),
            )
            .route(
                "/api/mail/messages/{id}",
                web::get().to(MailRead::get_mail_message),
            )
            .route(
                "/api/mail/messages/{id}",
                web::post().to(MailWrite::post_mail_message),
            )
            .route(
                "/api/mail/messages/{id}",
                web::delete().to(MailWrite::delete_mail_message),
            )
            .route(
                "/api/mail/messages/{id}/html",
                web::get().to(MailHtml::get_mail_html),
            )
            .route(
                "/api/mail/messages/{id}/raw",
                web::get().to(MailFiles::get_mail_raw),
            )
            .route("/api/mail/keys", web::get().to(MailKeys::get_mail_keys))
            .route("/api/mail/keys", web::put().to(MailKeys::put_mail_keys))
            .route(
                "/api/mail/keys",
                web::delete().to(MailKeys::delete_mail_keys),
            )
            .route(
                "/api/mail/keys/find",
                web::get().to(MailKeys::find_mail_keys),
            )
            .route(
                "/api/mail/attachments/{blob}",
                web::get().to(MailFiles::get_mail_attachment),
            );
    }
}
