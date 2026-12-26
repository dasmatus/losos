//! `/api/vms`: virtual machines on the mesh, the market's third kind
//! (`edge/registrar/src/vms.rs`). Every action is refused unless this box
//! shares its storage (`crate::losos::cmd_vm_op`). Onboarding is the
//! market's; the images are in `vm_images`.

use super::{err, field_str, field_u64, guarded, relayed, Api};
use crate::market::Op;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::Value;

impl super::Routes {
    /// The catalogue, orders and this box's own offer.
    pub(super) fn machines(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/vms", web::get().to(Self::get_vms))
            .route("/api/vms/orders", web::post().to(Self::post_vm_order))
            .route("/api/vms/listings", web::post().to(Self::post_vm_listing))
            .route(
                "/api/vms/listings/close",
                web::post().to(Self::post_vm_listing_close),
            );
    }

    /// `GET /api/vms`: the catalogue, the machine listings, this box's
    /// account and its machines' replicas; `{"available": false, "reason":
    /// ...}` when the box does not share its storage or no official edge
    /// runs machines.
    async fn get_vms(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        relayed(&api, &req, "/api/vms", false, crate::losos::cmd_vms).await
    }

    /// One machine action, built from the body and relayed to the edge.
    pub(super) async fn post_vm(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
        route: &'static str,
        build: fn(&Value) -> Option<Op>,
    ) -> HttpResponse {
        let doc = serde_json::from_slice::<Value>(&body).unwrap_or_default();
        let Some(op) = build(&doc) else {
            return guarded(&api, &req, route, true, || {
                err(
                    StatusCode::BAD_REQUEST,
                    "the request body is missing a required field",
                )
            });
        };
        relayed(&api, &req, route, true, move |losos| {
            crate::losos::cmd_vm_op(losos, &op)
        })
        .await
    }

    /// `POST /api/vms/orders` `{listing_id, quantity, image, name,
    /// user_data?}`.
    async fn post_vm_order(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::post_vm(api, req, body, "/api/vms/orders", |doc| {
            Some(Op::VmOrder {
                listing_id: field_str(doc, "listing_id")?,
                quantity: field_u64(doc, "quantity")?,
                image: field_str(doc, "image")?,
                name: field_str(doc, "name")?,
                user_data: field_str(doc, "user_data").filter(|text| !text.trim().is_empty()),
            })
        })
        .await
    }

    /// `POST /api/vms/listings` `{unit_price, capacity}`: offer replicas of
    /// machines on this box, priced per replica-month.
    async fn post_vm_listing(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::post_vm(api, req, body, "/api/vms/listings", |doc| {
            Some(Op::List {
                kind: "vm".to_string(),
                unit_price: field_u64(doc, "unit_price")?,
                capacity: field_u64(doc, "capacity")?,
            })
        })
        .await
    }

    async fn post_vm_listing_close(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::post_vm(api, req, body, "/api/vms/listings/close", |doc| {
            Some(Op::Close {
                listing_id: field_str(doc, "listing_id")?,
            })
        })
        .await
    }
}
