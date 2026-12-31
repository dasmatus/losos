//! Text search, apps, the market, your apps, AI, domains and
//! the configuration.

use super::Routes;
use crate::http::apps::AppRoutes;
use crate::http::builder::BuilderRoutes;
use crate::http::lab_order::LabOrder;
use crate::http::market::llm_chat::ModelChat;
use crate::http::market::onramp::Onramp;
use crate::http::market::orders::MarketOrders;
use crate::http::market::relay::MarketRelay;
use crate::http::market::taps::ModelTaps;
use crate::http::search::lists::PinLists;
use crate::http::search::text::TextSearch;
use crate::http::system::config::ConfigRoutes;
use crate::http::system::domains::DomainRoutes;
use crate::http::user_apps::UserApps;
use actix_web::web;

impl Routes {
    /// Text search, apps and the market.
    pub(super) fn market(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/cloud/text", web::get().to(TextSearch::get_cloud_text))
            .route("/api/repos/text", web::get().to(TextSearch::get_git_text))
            .route("/api/apps", web::get().to(AppRoutes::get_apps))
            .route(
                "/api/apps/compose",
                web::post().to(AppRoutes::post_app_compose),
            )
            .route(
                "/api/apps/compose/{release}",
                web::get().to(AppRoutes::get_app_compose),
            )
            .route("/api/apps/check", web::post().to(AppRoutes::post_app_check))
            .route(
                "/api/apps/remove",
                web::post().to(AppRoutes::post_app_remove),
            )
            .route("/api/market", web::get().to(MarketRelay::get_market))
            .route(
                "/api/market/listings",
                web::post().to(MarketOrders::post_market_listing),
            )
            .route(
                "/api/market/listings/close",
                web::post().to(MarketOrders::post_market_close),
            )
            .route(
                "/api/market/orders",
                web::post().to(MarketOrders::post_market_order),
            )
            .route(
                "/api/market/payout",
                web::post().to(MarketOrders::post_market_payout),
            )
            .route(
                "/api/market/release",
                web::post().to(MarketOrders::post_market_release),
            )
            .route(
                "/api/market/confirm",
                web::post().to(MarketOrders::post_market_confirm),
            )
            .route(
                "/api/market/fees/pay",
                web::post().to(MarketOrders::post_market_fees_pay),
            )
            .route(
                "/api/market/coins/key",
                web::post().to(MarketOrders::post_market_coin_key),
            )
            .route(
                "/api/market/coins/pay",
                web::post().to(MarketOrders::post_market_coin_pay),
            )
            .route(
                "/api/market/rpc",
                web::post().to(MarketOrders::post_market_rpc),
            )
            .configure(Self::apps_and_models);
    }

    /// The owner's own apps, rented models, AI, domains, configuration.
    fn apps_and_models(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/user-apps", web::get().to(UserApps::get_user_apps))
            .route("/api/user-apps", web::post().to(UserApps::post_user_app))
            .route(
                "/api/user-apps/check",
                web::post().to(UserApps::post_user_app_check),
            )
            .route("/api/user-apps/{id}", web::get().to(UserApps::get_user_app))
            .route(
                "/api/user-apps/{id}",
                web::delete().to(UserApps::delete_user_app),
            )
            .route(
                "/api/user-apps/{id}/data",
                web::get().to(UserApps::get_user_app_data),
            )
            .route(
                "/api/user-apps/{id}/data",
                web::post().to(UserApps::post_user_app_data),
            )
            .route(
                "/api/market/onramp",
                web::post().to(Onramp::post_market_onramp),
            )
            .route(
                "/api/market/onramp/status",
                web::post().to(Onramp::post_market_onramp_status),
            )
            .route(
                "/api/market/llm/models",
                web::post().to(ModelTaps::post_market_llm_models),
            )
            .route(
                "/api/market/llm/chat",
                web::post().to(ModelChat::post_market_llm_chat),
            )
            .route(
                "/api/market/taps",
                web::post().to(ModelTaps::post_market_taps),
            )
            .route(
                "/api/market/taps/confirm",
                web::post().to(ModelTaps::post_market_taps_confirm),
            )
            .route(
                "/api/market/taps/stop",
                web::post().to(ModelTaps::post_market_taps_stop),
            )
            .route("/api/ai", web::get().to(BuilderRoutes::get_ai))
            .route("/api/builder", web::get().to(BuilderRoutes::get_builder))
            .route(
                "/api/builder/builds",
                web::post().to(BuilderRoutes::post_builder_start),
            )
            .route(
                "/api/builder/builds/{id}",
                web::get().to(BuilderRoutes::get_builder_build),
            )
            .route(
                "/api/builder/builds/{id}",
                web::delete().to(BuilderRoutes::delete_builder_build),
            )
            .route(
                "/api/builder/builds/{id}/tried",
                web::post().to(BuilderRoutes::post_builder_tried),
            )
            .route("/api/lab/order", web::get().to(LabOrder::get_lab_order))
            .route("/api/lab/order", web::post().to(LabOrder::post_lab_order))
            .route(
                "/api/lab/order/pay",
                web::post().to(LabOrder::post_lab_order_pay),
            )
            .route("/api/domains", web::get().to(DomainRoutes::get_domains))
            .route(
                "/api/domains",
                web::post().to(DomainRoutes::post_domain_add),
            )
            .route(
                "/api/domains/remove",
                web::post().to(DomainRoutes::post_domain_remove),
            )
            .route(
                "/api/domains/wallet",
                web::post().to(DomainRoutes::post_domain_wallet),
            )
            .route("/api/options", web::get().to(ConfigRoutes::get_options))
            .route("/api/site", web::get().to(ConfigRoutes::get_site))
            .route("/api/site", web::post().to(ConfigRoutes::post_site))
            .route("/api/config", web::get().to(ConfigRoutes::get_config))
            .route(
                "/api/config/sync",
                web::post().to(ConfigRoutes::post_config_sync),
            )
            .route(
                "/api/config/update",
                web::post().to(ConfigRoutes::post_config_update),
            )
            .route("/api/cloud/files", web::get().to(PinLists::get_cloud_files))
            .route("/api/repos/repos", web::get().to(PinLists::get_git_repos))
            .configure(Self::market_jobs)
            .configure(Self::jobs);
    }
}
