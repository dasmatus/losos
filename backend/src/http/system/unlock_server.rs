//! The Tang server the box asks before its disk opens.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::unlock_server::{cmd_clear, cmd_set, cmd_show, ThisDisk, UnlockServer};
use actix_web::{web, HttpRequest, HttpResponse};

/// The body of `POST /api/unlock-server`.
#[derive(serde::Deserialize)]
pub(in crate::http) struct UnlockServerBody {
    url: String,
    thumbprint: String,
}

/// `/api/unlock-server`, admin only: it decides who can open the disk.
pub(in crate::http) struct UnlockServerRoutes;

impl UnlockServerRoutes {
    const PATH: &str = "/api/unlock-server";

    /// The setting, and whether the box has started through it.
    pub(in crate::http) async fn get(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, Self::PATH, false, || {
            Reply::run(&api, |l| cmd_show(l, &mut ThisDisk))
        })
        .await
    }

    /// Seal the disk key to a server and rebuild. The sealing is waited for,
    /// so a wrong address is refused here and not at the next start.
    pub(in crate::http) async fn post(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<UnlockServerBody>,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, Self::PATH, true, || {
            Reply::run(&api, |l| {
                let server = UnlockServer::new(&body.url, &body.thumbprint)?;
                cmd_set(l, &mut ThisDisk, &server)
            })
        })
        .await
    }

    /// Ask no server any more, and rebuild.
    pub(in crate::http) async fn delete(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, Self::PATH, true, || {
            Reply::run(&api, |l| cmd_clear(l, &mut ThisDisk))
        })
        .await
    }
}
