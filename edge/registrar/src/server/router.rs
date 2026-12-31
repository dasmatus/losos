//! The edge's routes: the API behind the guard, and the routes merged
//! after it that stream bodies too large or too slow for its budget.

use crate::server::passport::PassportRoutes;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{get, post};
use axum::Router;
use miette::{IntoDiagnostic, Result, WrapErr};

use super::graph::Endpoint;
use super::{guard, secondary, AppState, MAX_BODY_BYTES, MAX_WEBHOOK_BYTES, OPERATOR_CALL_ROUTE};

impl AppState {
    /// Every route, the guard around those it covers.
    /// # Errors
    /// When the GraphQL schema does not hold together.
    pub(super) fn router(&self) -> Result<Router> {
        let api = Self::api_routes()
            .merge(Self::market_routes())
            // Bound at the router so an oversized body never materialises.
            .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
            // Added last, so outermost: the timeout and the concurrency cap cover
            // body reading, routing and 404s, not just handler bodies.
            .layer(middleware::from_fn_with_state(self.clone(), guard))
            .with_state(self.clone());
        // Mesh CI (`ci`): long claims, big bodies, caps of its own.
        let ci = super::ci::router(self.clone());
        // T3 Code's environment relay: waits for a box, with its own body cap.
        let t3env = super::t3code::t3code_env::EnvRoutes::t3code_env_router(self.clone());
        // The same two over GraphQL, each field with its route's own limits.
        let graph = Endpoint::router(
            self.clone(),
            api.clone().merge(ci.clone()).merge(t3env.clone()),
        )
        .into_diagnostic()
        .wrap_err("read the GraphQL schema")?;
        // Merged after the layers above, so none of them applies: a disk
        // image is gigabytes and takes minutes. `vm::transfer_router` has
        // its own cap, idle timeout and size limit.
        Ok(api
            .merge(graph)
            .merge(super::vm::transfer_router(self.clone()))
            // A box's backup on the storage it bought: packs of megabytes, many
            // of them (`storage`), with its own cap.
            .merge(super::storage::Door::router(self.clone()))
            // The same for the manage page: an app install on a box outlasts
            // the API's budget (`manage`).
            .merge(super::manage::router(self.clone()))
            .merge(super::llm::chat_router(self.clone()))
            .merge(
                ci.merge(super::ci_artifacts::ArtifactRoutes::router(self.clone()))
                    .merge(t3env),
            ))
    }

    /// The registrar's own routes, the passports, the exit, federation,
    /// secondary clusters, custom domains and the terminal.
    fn api_routes() -> Router<AppState> {
        Router::new()
            // The edge as its boxes' Tang server (`tang`).
            .merge(super::tang::routes())
            // The address that opens the box an account is on (`sign_in`).
            .merge(super::sign_in::Routes::router())
            .route("/health", get(super::health))
            .route("/tunnel-pin", get(super::tunnel_pin))
            .route("/calls/relay", get(super::calls_relay_info))
            .route("/calls/guest-link", post(super::calls_guest_link))
            // An open gateway's passport (`crate::gateway`): unauthenticated, a
            // box asks before it trusts anything. The settings route is
            // authenticated by the owner's OpenPGP signature over the body.
            .route("/passport", get(PassportRoutes::passport_route))
            .route("/passport/edge-key", get(super::passport_edge_key))
            .route("/passport/attest", post(PassportRoutes::passport_attest))
            .route(
                "/passport/settings",
                post(PassportRoutes::passport_settings),
            )
            .route("/register", post(super::register))
            .route("/exit", post(super::exit_enrol))
            .route("/exit/leave", post(super::exit_leave))
            // T3 Code on this edge, for the boxes that run its agents (`t3code`).
            .route("/t3code", post(super::t3code::T3Req::answer))
            .route("/heartbeat", post(super::heartbeat))
            .route("/deregister", post(super::deregister))
            // Same operation under a clearer name; the announce client never
            // calls either, so there is no wire-compat constraint to honour.
            .route("/unregister", post(super::deregister))
            // Inside the body cap, the timeout and the concurrency semaphore, like
            // every other route: Traefik's `register.<domain>` router has no path
            // rule, so this one is on the public internet too.
            .route("/cluster/join", post(super::cluster_join))
            .route("/cluster/lan", post(super::lan_swarm::LanJoin::answer))
            .route("/cluster/pool", post(super::pool::PoolAsk::answer))
            // Federation (crate::relay): a spoke lists the boxes it serves.
            .route("/relay", post(super::relay_route))
            // Secondary clusters (crate::secondary): what a box reads to learn
            // which tier its link to this edge is, and the gateways' sync.
            .route("/cluster/secondary", get(super::secondary_info))
            .route(secondary::SYNC_ROUTE, post(super::secondary_sync))
            // Custom domains (crate::domains). 503 unless the edge serves a zone
            // and is a claimed gateway (crate::gateway); appliance token like
            // the market. None of them looks anything up in DNS: an add kicks
            // the reconciler, which does, outside the request's 5 s budget.
            .route("/domains/list", post(super::domains_list))
            .route("/domains/add", post(super::domains_add))
            .route("/domains/remove", post(super::domains_remove))
            .route("/domains/wallet", post(super::domains_wallet))
            // The terminal (crate::operator, docs/edge-terminal.md). 404 unless
            // the edge was started with `--access-dir`. The call is authenticated
            // by its envelope; the token routes by a GitHub account, like the
            // certificate push.
            .route("/operator/host-key", get(super::operator::host_key))
            .route(
                OPERATOR_CALL_ROUTE,
                post(super::operator::call)
                    .layer(DefaultBodyLimit::max(crate::operator::MAX_ENVELOPE_BYTES)),
            )
            .route(
                "/operator/tokens",
                post(super::operator::Tokens::create_token),
            )
            .route(
                "/operator/tokens/list",
                post(super::operator::Tokens::list_tokens),
            )
            .route(
                "/operator/tokens/revoke",
                post(super::operator::revoke_token),
            )
    }

    /// The optional market, settled in USDC and coins.
    fn market_routes() -> Router<AppState> {
        Router::new()
            // The optional market, settled in USDC and coins. Every route answers
            // 503 unless the edge was started with `--market-usdc`. Browsing is
            // anonymous and shows no seller identity; everything else takes the
            // appliance token like the routes above.
            .route(
                "/market/listings",
                get(super::market_browse).post(super::market_list),
            )
            .route("/market/listings/close", post(super::market_close))
            .route("/market/orders", post(super::market_order))
            .route("/market/payout", post(super::market_payout))
            .route("/market/sales/release", post(super::market_release))
            .route("/market/confirm", post(super::market_confirm))
            .route(
                "/market/escrow/decisions",
                post(super::market_escrow_decisions),
            )
            .route("/market/escrow/sign", post(super::market_escrow_sign))
            .route("/market/coins/key", post(super::market_coin_key))
            .route("/market/coins/pay", post(super::market_coin_pay))
            .route("/market/fees/pay", post(super::market_fees_pay))
            .route("/market/rpc", post(super::market_rpc))
            .merge(super::jobs::Jobs::routes())
            .route("/market/account", post(super::market_account))
            .route("/market/storage-door", post(super::storage::DoorReq::set))
            // Pay as you go for AI models (`llm`). The chat route is merged
            // below, outside the guard.
            .route("/market/llm/models", post(super::llm::overview))
            .route("/market/taps", post(super::llm::quote))
            .route("/market/taps/confirm", post(super::llm::confirm))
            .route("/market/taps/stop", post(super::llm::stop))
            .route("/market/hardware", get(super::market_hardware))
            .route("/market/hardware/orders", post(super::hardware::order))
            .route("/market/hardware/pay", post(super::hardware::pay))
            // Virtual machines (crate::vms): the catalogue is anonymous like the
            // shelf, the rest take the appliance token. The two file transfers
            // are merged below, outside the body cap and the timeout.
            .route("/market/vm-images", get(super::vm::catalogue))
            .route("/market/vm-images/ticket", post(super::vm::ticket))
            .route("/market/vm-images/remove", post(super::vm::remove))
            .route("/market/vms/status", post(super::vm::status))
            // Euros to USDC at Binance (crate::onramp): 503 unless the edge has
            // a Binance partner. The two box routes take the appliance token;
            // the webhook is authenticated by Binance's signature.
            .route("/market/onramp", post(super::onramp_create))
            .route("/market/onramp/status", post(super::onramp_status))
            .route(
                "/market/onramp/webhook",
                post(super::onramp_webhook).layer(DefaultBodyLimit::max(MAX_WEBHOOK_BYTES)),
            )
    }
}
