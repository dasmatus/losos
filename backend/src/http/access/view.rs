//! Terminal access: whether it is on, and the box's own key.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use std::future::ready;

/// Terminal access: whether it is on, and the box's own key.
pub(in crate::http) struct AccessView;

impl AccessView {
    /// The access state, or the sentence that says why there is none.
    pub(in crate::http) fn access_ready(api: &Api) -> Result<&crate::access::Ready, &str> {
        match &api.access {
            crate::access::Access::Ready(r) => Ok(r),
            crate::access::Access::Broken(why) => Err(why),
        }
    }

    /// The 503 for a box whose terminal access is off.
    pub(in crate::http) fn access_off(why: &str) -> HttpResponse {
        Reply::err(StatusCode::SERVICE_UNAVAILABLE, why)
    }

    /// `GET /api/access`: the box's key, the seeded keys and the tokens.
    ///
    /// A person sees their own tokens; an administrator sees everyone's.
    pub(in crate::http) async fn get_access(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(
            &api,
            &req,
            "/api/access",
            false,
            |who| match Self::access_ready(&api) {
                Ok(ready) => match crate::access::overview(ready) {
                    Ok(mut v) => {
                        if !who.is_admin() {
                            let me = who.person().map(|p| p.name().as_str());
                            if let Some(tokens) = v.get_mut("tokens").and_then(|t| t.as_array_mut())
                            {
                                tokens.retain(|t| t.get("owner").and_then(|o| o.as_str()) == me);
                            }
                        }
                        HttpResponse::Ok().json(v)
                    }
                    Err(e) => Reply::error_response(&e),
                },
                Err(why) => Self::access_off(why),
            },
        )
        .await
    }

    /// `GET /api/access/host-key`: the box's public key, for the terminal to
    /// pin on first contact, and where it reaches the box through the edge when
    /// that is open to it (`edgeUrl`). Public by nature; LAN-only like all of
    /// `/api/` unless losos.access.throughEdge lets the tunnel through to it.
    pub(in crate::http) async fn get_access_host_key(api: web::Data<Api>) -> HttpResponse {
        ready(match Self::access_ready(&api) {
            Ok(ready) => HttpResponse::Ok().json(serde_json::json!({
                "fingerprint": ready.host().fingerprint(),
                "publicKey": ready.host().armored_public(),
                "edgeUrl": ready.edge_url(),
            })),
            Err(why) => Self::access_off(why),
        })
        .await
    }
}
