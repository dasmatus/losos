//! Which part of the cloud answers a request, by its path.

use super::State;
use crate::cloud::util::decode_path;
use crate::cloud::{api, dav, nc};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_cloud_core::server::{Door, Open};

pub(super) struct Routing;

impl Routing {
    pub(super) async fn route(
        req: HttpRequest,
        body: web::Payload,
        state: web::Data<State>,
    ) -> HttpResponse {
        let cloud = &*state.cloud;
        let path = req.path().to_owned();
        let method = req.method().as_str().to_owned();
        if super::cross_site(&req) {
            return api::error(
                StatusCode::FORBIDDEN,
                "crossSite",
                "a request from another site",
            );
        }

        // What answers without anyone signed in.
        match Open::of(&method, &path) {
            Some(Open::Status) => return nc::status(cloud),
            Some(Open::Capabilities) => {
                return nc::ocs(&req, StatusCode::OK, "", &nc::capabilities(cloud))
            }
            Some(Open::FlowStart) => return nc::flow_start(&req, cloud),
            Some(Open::FlowPoll) => {
                return match dav::read_body(body, 1 << 16).await {
                    Ok(b) => nc::flow_poll(&req, cloud, &b),
                    Err(r) => *r,
                }
            }
            Some(Open::DavOptions) => return dav::options(),
            None => {}
        }
        if let Some(r) = Routing::redirect(&path) {
            return r;
        }
        if let Some(r) = crate::cloud::share::public(&req, cloud, &method, &path) {
            return r;
        }
        // A calendar its owner published, read by anyone holding the address.
        if let Some(r) = crate::cloud::calendar::Routes::public(cloud, &method, &path) {
            return r;
        }
        // A knowledge base's site: open to anyone or to people signed in,
        // which nginx says by naming them (modules/cloud.nix, /kb/api/).
        if path.starts_with("/kb/api/") {
            let who = super::identify(&state, &req).ok();
            return crate::cloud::notes::kb::public(&req, cloud, who.as_ref(), &path);
        }

        let who = match super::identify(&state, &req) {
            Ok(w) => w,
            Err(refusal) => return super::unauthorized(&req, &refusal),
        };

        if let Some(r) = Routing::client_signed_in(&req, cloud, &who, &method, &path) {
            return r;
        }
        match Door::of(&path) {
            Door::Dav => {
                let ctx = dav::Ctx {
                    cloud,
                    who: &who,
                    req: &req,
                };
                dav::handle(ctx, body).await
            }
            Door::Calendar(parts) => {
                // A calendar an app made may have a space or an @ in its name.
                let named: Vec<String> = parts
                    .into_iter()
                    .map(|part| decode_path(part).unwrap_or_else(|| part.to_owned()))
                    .collect();
                let segs: Vec<&str> = named.iter().map(String::as_str).collect();
                crate::cloud::calendar::Routes::api(&req, &state.cloud, &who, &segs, body).await
            }
            Door::Api => api::handle(&req, cloud, &who, body).await,
            Door::Ocs => crate::cloud::share::ocs(&req, cloud, &who, body).unwrap_or_else(|| {
                nc::ocs(
                    &req,
                    StatusCode::NOT_FOUND,
                    "no such call",
                    &serde_json::Value::Null,
                )
            }),
            Door::Nowhere => HttpResponse::NotFound().finish(),
        }
    }
}
