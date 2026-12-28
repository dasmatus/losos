//! The routes as the GraphQL endpoints use them, and who may ask those.

use super::State;
use crate::cloud::graph::Asker;
use crate::cloud::Cloud;
use actix_web::{web, HttpRequest, HttpResponse};
use std::sync::Arc;

pub struct Served;

impl Served {
    /// Every route, as the GraphQL fields call them.
    pub fn inside(
        cloud: Arc<Cloud>,
        trust_header: bool,
    ) -> impl Fn(&mut web::ServiceConfig) + Clone + Send + 'static {
        let shared = web::Data::new(cloud.clone());
        let state = web::Data::new(State {
            cloud,
            trust_header,
        });
        move |cfg: &mut web::ServiceConfig| {
            cfg.app_data(state.clone()).app_data(shared.clone());
            crate::cloud::extensions::scopes(cfg, &state.cloud);
            cfg.default_service(web::to(super::handle));
        }
    }

    /// LosOS Cloud answers the person signed in, and nobody else.
    pub(super) fn person(req: &HttpRequest) -> Result<Asker, Box<HttpResponse>> {
        let Some(state) = req.app_data::<web::Data<State>>() else {
            return Err(Box::new(HttpResponse::InternalServerError().finish()));
        };
        match super::identify(state, req) {
            Ok(_) => Ok(Asker::Known),
            Err(refusal) => Err(Box::new(super::unauthorized(req, &refusal))),
        }
    }

    /// A knowledge base's site may be open to anyone; its routes say which.
    /// Wrong passwords are turned away here, not tried once for each field.
    pub(super) fn reader(req: &HttpRequest) -> Result<Asker, Box<HttpResponse>> {
        match Served::person(req) {
            Err(refused) if req.headers().contains_key("authorization") => Err(refused),
            Err(_) => Ok(Asker::Anyone),
            known => known,
        }
    }
}
