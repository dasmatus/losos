//! Text search, apps, the market, your apps, AI, machines, domains and
//! the configuration.

use super::{
    delete_builder_build, delete_user_app, get_ai, get_apps, get_builder, get_builder_build,
    get_cloud_files, get_cloud_text, get_config, get_domains, get_git_repos, get_git_text,
    get_lab_order, get_market, get_options, get_site, get_user_app, get_user_app_data,
    get_user_apps, get_vms, post_app_compose, post_app_remove, post_builder_start,
    post_builder_tried, post_config_sync, post_config_update, post_domain_add, post_domain_remove,
    post_domain_wallet, post_lab_order, post_lab_order_pay, post_market_close,
    post_market_coin_key, post_market_coin_pay, post_market_confirm, post_market_fees_pay,
    post_market_listing, post_market_llm_chat, post_market_llm_models, post_market_onramp,
    post_market_onramp_status, post_market_order, post_market_payout, post_market_release,
    post_market_rpc, post_market_taps, post_market_taps_confirm, post_market_taps_stop, post_site,
    post_user_app, post_user_app_check, post_user_app_data, post_vm_image_remove, post_vm_listing,
    post_vm_listing_close, post_vm_order, put_vm_image, Routes,
};
use actix_web::web;

impl Routes {
    /// Search, apps, the market, AI, machines, domains, configuration.
    pub(super) fn market(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/cloud/text", web::get().to(get_cloud_text))
            .route("/api/repos/text", web::get().to(get_git_text))
            .route("/api/apps", web::get().to(get_apps))
            .route("/api/apps/compose", web::post().to(post_app_compose))
            .route("/api/apps/remove", web::post().to(post_app_remove))
            .route("/api/market", web::get().to(get_market))
            .route("/api/market/listings", web::post().to(post_market_listing))
            .route(
                "/api/market/listings/close",
                web::post().to(post_market_close),
            )
            .route("/api/market/orders", web::post().to(post_market_order))
            .route("/api/market/payout", web::post().to(post_market_payout))
            .route("/api/market/release", web::post().to(post_market_release))
            .route("/api/market/confirm", web::post().to(post_market_confirm))
            .route("/api/market/fees/pay", web::post().to(post_market_fees_pay))
            .route(
                "/api/market/coins/key",
                web::post().to(post_market_coin_key),
            )
            .route(
                "/api/market/coins/pay",
                web::post().to(post_market_coin_pay),
            )
            .route("/api/market/rpc", web::post().to(post_market_rpc))
            .route("/api/user-apps", web::get().to(get_user_apps))
            .route("/api/user-apps", web::post().to(post_user_app))
            .route("/api/user-apps/check", web::post().to(post_user_app_check))
            .route("/api/user-apps/{id}", web::get().to(get_user_app))
            .route("/api/user-apps/{id}", web::delete().to(delete_user_app))
            .route("/api/user-apps/{id}/data", web::get().to(get_user_app_data))
            .route(
                "/api/user-apps/{id}/data",
                web::post().to(post_user_app_data),
            )
            .route("/api/market/onramp", web::post().to(post_market_onramp))
            .route(
                "/api/market/onramp/status",
                web::post().to(post_market_onramp_status),
            )
            .route(
                "/api/market/llm/models",
                web::post().to(post_market_llm_models),
            )
            .route("/api/market/llm/chat", web::post().to(post_market_llm_chat))
            .route("/api/market/taps", web::post().to(post_market_taps))
            .route(
                "/api/market/taps/confirm",
                web::post().to(post_market_taps_confirm),
            )
            .route(
                "/api/market/taps/stop",
                web::post().to(post_market_taps_stop),
            )
            .route("/api/ai", web::get().to(get_ai))
            .route("/api/builder", web::get().to(get_builder))
            .route("/api/builder/builds", web::post().to(post_builder_start))
            .route("/api/builder/builds/{id}", web::get().to(get_builder_build))
            .route(
                "/api/builder/builds/{id}",
                web::delete().to(delete_builder_build),
            )
            .route(
                "/api/builder/builds/{id}/tried",
                web::post().to(post_builder_tried),
            )
            .route("/api/vms", web::get().to(get_vms))
            .route("/api/vms/orders", web::post().to(post_vm_order))
            .route("/api/vms/listings", web::post().to(post_vm_listing))
            .route(
                "/api/vms/listings/close",
                web::post().to(post_vm_listing_close),
            )
            .route("/api/vms/images", web::put().to(put_vm_image))
            .route(
                "/api/vms/images/remove",
                web::post().to(post_vm_image_remove),
            )
            .route("/api/lab/order", web::get().to(get_lab_order))
            .route("/api/lab/order", web::post().to(post_lab_order))
            .route("/api/lab/order/pay", web::post().to(post_lab_order_pay))
            .route("/api/domains", web::get().to(get_domains))
            .route("/api/domains", web::post().to(post_domain_add))
            .route("/api/domains/remove", web::post().to(post_domain_remove))
            .route("/api/domains/wallet", web::post().to(post_domain_wallet))
            .route("/api/options", web::get().to(get_options))
            .route("/api/site", web::get().to(get_site))
            .route("/api/site", web::post().to(post_site))
            .route("/api/config", web::get().to(get_config))
            .route("/api/config/sync", web::post().to(post_config_sync))
            .route("/api/config/update", web::post().to(post_config_update))
            .route("/api/cloud/files", web::get().to(get_cloud_files))
            .route("/api/repos/repos", web::get().to(get_git_repos))
            .configure(Self::market_jobs)
            .configure(Self::jobs);
    }
}
