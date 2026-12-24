//! Which part of the cloud answers a request, by its path.

use super::State;
use crate::cloud::util::decode_path;
use crate::cloud::{api, dav, nc};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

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
        match (method.as_str(), path.as_str()) {
            ("GET" | "HEAD", "/status.php") => return nc::status(cloud),
            ("GET", "/ocs/v1.php/cloud/capabilities" | "/ocs/v2.php/cloud/capabilities") => {
                return nc::ocs(&req, StatusCode::OK, "", &nc::capabilities(cloud))
            }
            ("POST", "/index.php/login/v2") => return nc::flow_start(&req, cloud),
            ("POST", "/index.php/login/v2/poll") => {
                return match dav::read_body(body, 1 << 16).await {
                    Ok(b) => nc::flow_poll(&req, cloud, &b),
                    Err(r) => *r,
                }
            }
            ("OPTIONS", p) if p.starts_with("/remote.php/") => return dav::options(),
            _ => {}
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
        if path.starts_with("/remote.php/") {
            return dav::handle(
                dav::Ctx {
                    cloud,
                    who: &who,
                    req: &req,
                },
                body,
            )
            .await;
        }
        if let Some(rest) = path.strip_prefix("/cloud/api/calendar") {
            if rest.is_empty() || rest.starts_with('/') {
                // A calendar an app made may have a space or an @ in its name.
                let named = rest.split('/').filter(|part| !part.is_empty());
                let named: Vec<String> = named
                    .map(|part| decode_path(part).unwrap_or_else(|| part.to_owned()))
                    .collect();
                let segs: Vec<&str> = named.iter().map(String::as_str).collect();
                return crate::cloud::calendar::Routes::api(&req, &state.cloud, &who, &segs, body)
                    .await;
            }
        }
        if path == "/cloud/api" || path.starts_with("/cloud/api/") {
            return api::handle(&req, cloud, &who, body).await;
        }
        if path.starts_with("/ocs/") {
            if let Some(r) = crate::cloud::share::ocs(&req, cloud, &who, body) {
                return r;
            }
            return nc::ocs(
                &req,
                StatusCode::NOT_FOUND,
                "no such call",
                &serde_json::Value::Null,
            );
        }
        HttpResponse::NotFound().finish()
    }
}
