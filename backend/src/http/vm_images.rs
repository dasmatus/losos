//! `/api/vms/images`: this box's own disk images on the edge: the ticket to
//! send one, the browser's upload, and removing one.

use super::vms::bodies::{Bodies, RemoveImage};
use super::{Api, Guard};
use crate::http::asked::Asked;
use crate::http::gate::Gate;
use crate::http::reply::Reply;
use crate::losos::Losos;
use crate::market::{ConfigEnv, Op, Refused};
use crate::vm_upload::edge_pipe::EdgePipe;
use crate::vm_upload::Answer;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use anyhow::Context;
use serde_json::Value;

#[derive(serde::Deserialize)]
struct ImageQuery {
    name: String,
    #[serde(default)]
    efi: Option<String>,
}

/// The edge's leave to send one image.
pub(super) struct Ticket {
    registrar_url: String,
    /// The TLS key the edge proved it holds.
    tls_key: String,
    upload_path: String,
    upload_id: Option<String>,
    max_bytes: Option<u64>,
}

impl Ticket {
    /// Ask the edge for one. Blocks on it, so never on a request thread.
    pub(super) fn take(api: &Api, name: &str, efi: bool) -> anyhow::Result<Self> {
        let op = Op::VmTicket {
            name: name.to_string(),
            efi,
        };
        let registrar_url = ConfigEnv::read()
            .context("the registrar is unset")?
            .registrar_url()
            .clone();
        // Before the ticket, which the edge would hold for an hour.
        let edge = api.backend.clone().edge_status()?;
        crate::edge::MarketGate::check(&edge)?;
        let tls_key = crate::edge::MarketGate::pin(&edge, &registrar_url)
            .context("the edge's TLS key is unknown")?;
        let ticket = crate::losos::cmd_vm_op(&mut api.backend.clone(), &op)?;
        Ok(Self {
            tls_key,
            registrar_url: registrar_url.clone(),
            upload_path: Asked::field_str(&ticket, "upload_path")
                .context("the edge's upload ticket named no path")?,
            upload_id: Asked::field_str(&ticket, "upload_id"),
            max_bytes: ticket.get("max_bytes").and_then(Value::as_u64),
        })
    }

    /// Start sending an image of `size` bytes.
    pub(super) fn open(&self, size: u64) -> anyhow::Result<EdgePipe> {
        if self.max_bytes.is_some_and(|most| size > most) {
            return Err(
                Refused::new(413, "that image is larger than the edge takes".to_string()).into(),
            );
        }
        self.pipe()
    }

    fn pipe(&self) -> anyhow::Result<EdgePipe> {
        EdgePipe::open(&self.registrar_url, &self.upload_path, &self.tls_key)
    }

    /// Have the edge forget the image, whole or half sent, so a copy that
    /// came to nothing does not count against the box's images. An edge out
    /// of reach forgets it by itself once the ticket runs out.
    pub(super) fn give_back(self, api: &Api) {
        let Some(upload_id) = self.upload_id else {
            return;
        };
        let op = Op::VmRemove { upload_id };
        // Not `cmd_vm_op`: sharing may have been turned off meanwhile.
        if let Err(error) = crate::losos::cmd_market_op(&mut api.backend.clone(), &op) {
            tracing::warn!(?error, "the edge still holds an unfinished image");
        }
    }
}

impl super::Routes {
    /// Uploads, and removing an image.
    pub(super) fn machine_images(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/vms/images", web::put().to(Self::put_vm_image))
            .service(
                web::resource("/api/vms/images/remove")
                    .app_data(Bodies::config())
                    .route(web::post().to(Self::post_vm_image_remove)),
            );
    }

    /// `POST /api/vms/images/remove` `{upload_id}`.
    async fn post_vm_image_remove(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<RemoveImage>,
    ) -> HttpResponse {
        let op = body.into_inner().into();
        Self::post_vm(api, req, "/api/vms/images/remove", op).await
    }

    /// `PUT /api/vms/images?name=<name>&efi=1` with the QCOW2 as the body.
    ///
    /// The edge checks the file, and its refusal comes back with its own
    /// words.
    async fn put_vm_image(
        api: web::Data<Api>,
        req: HttpRequest,
        query: web::Query<ImageQuery>,
        payload: web::Payload,
    ) -> HttpResponse {
        let route = "/api/vms/images";
        let who = match Gate::gate_at(&api, &req, route, None, true) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let answer = Self::upload(&api, query.into_inner(), payload).await;
        Guard::audit_outcome(&api, &req, route, &answer, &who);
        answer
    }

    async fn upload(
        api: &web::Data<Api>,
        image: ImageQuery,
        payload: web::Payload,
    ) -> HttpResponse {
        let asking = api.clone();
        let pipe = web::block(move || {
            let efi = matches!(image.efi.as_deref(), Some("1" | "true"));
            Ticket::take(&asking, &image.name, efi)?.pipe()
        });
        let pipe = match pipe.await.map_err(anyhow::Error::from).flatten() {
            Ok(pipe) => pipe,
            Err(error) => return Reply::error_response(&error),
        };
        match Answer::of_upload(pipe, payload).await {
            Ok(answer) => match answer.stored() {
                Ok(kept) => HttpResponse::Ok().json(kept),
                Err(refused) => Reply::error_response(&refused.into()),
            },
            Err(error) => {
                tracing::error!(?error, "image upload to the edge failed");
                Reply::err(StatusCode::BAD_GATEWAY, "the upload did not reach the edge")
            }
        }
    }
}
