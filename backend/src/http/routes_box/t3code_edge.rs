//! `GET /api/t3code/edge`: the T3 Code on this box's edge. Not a plugin's
//! route, because no plugin is handed the token the edge knows the box by.

use crate::http::market::relay::MarketRelay;
use crate::http::{Api, Routes};
use crate::t3code_edge::T3Edge;
use actix_web::http::header::{HeaderValue, CACHE_CONTROL};
use actix_web::{web, HttpRequest, HttpResponse};

impl Routes {
    pub(super) fn t3code(cfg: &mut web::ServiceConfig) {
        Routes::t3code_tools(cfg);
        cfg.route("/api/t3code/edge", web::get().to(Self::get_t3code_edge));
    }

    async fn get_t3code_edge(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        let mut answer = MarketRelay::relayed(&api, &req, "/api/t3code/edge", false, |_| {
            Ok(serde_json::to_value(T3Edge::ask())?)
        })
        .await;
        // It holds a sign-in code, so no cache keeps it.
        let headers = answer.headers_mut();
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        answer
    }
}
