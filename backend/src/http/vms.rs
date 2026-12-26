//! `/api/vms`: virtual machines on the mesh, the market's third kind
//! (`edge/registrar/src/vms.rs`). Every action is refused unless this box
//! shares its storage (`crate::losos::cmd_vm_op`). Onboarding is the
//! market's; the bodies are in `bodies`, the images in `vm_images`.

use crate::http::market::relay::MarketRelay;
pub(super) mod bodies;

use self::bodies::{Bodies, CloseListing, NewListing, NewOrder};
use super::Api;
use crate::market::Op;
use actix_web::{web, HttpRequest, HttpResponse};

impl super::Routes {
    /// The catalogue, orders and this box's own offer.
    pub(super) fn machines(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/vms", web::get().to(Self::get_vms))
            .service(
                web::resource("/api/vms/orders")
                    .app_data(Bodies::config())
                    .route(web::post().to(Self::post_vm_order)),
            )
            .service(
                web::resource("/api/vms/listings")
                    .app_data(Bodies::config())
                    .route(web::post().to(Self::post_vm_listing)),
            )
            .service(
                web::resource("/api/vms/listings/close")
                    .app_data(Bodies::config())
                    .route(web::post().to(Self::post_vm_listing_close)),
            );
    }

    /// `GET /api/vms`: the catalogue, the machine listings, this box's
    /// account and its machines' replicas; `{"available": false, "reason":
    /// ...}` when the box does not share its storage or no official edge
    /// sells machines.
    async fn get_vms(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        MarketRelay::relayed(&api, &req, "/api/vms", false, crate::losos::cmd_vms).await
    }

    /// One machine action, relayed to the edge.
    pub(super) async fn post_vm(
        api: web::Data<Api>,
        req: HttpRequest,
        route: &'static str,
        op: Op,
    ) -> HttpResponse {
        MarketRelay::relayed(&api, &req, route, true, move |losos| {
            crate::losos::cmd_vm_op(losos, &op)
        })
        .await
    }

    /// `POST /api/vms/orders` `{listing_id, quantity, image, name,
    /// user_data?}`.
    async fn post_vm_order(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<NewOrder>,
    ) -> HttpResponse {
        Self::post_vm(api, req, "/api/vms/orders", body.into_inner().into()).await
    }

    /// `POST /api/vms/listings` `{unit_price, capacity}`: offer replicas of
    /// machines on this box, priced per replica-month.
    async fn post_vm_listing(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<NewListing>,
    ) -> HttpResponse {
        Self::post_vm(api, req, "/api/vms/listings", body.into_inner().into()).await
    }

    async fn post_vm_listing_close(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<CloseListing>,
    ) -> HttpResponse {
        let op = body.into_inner().into();
        Self::post_vm(api, req, "/api/vms/listings/close", op).await
    }
}
