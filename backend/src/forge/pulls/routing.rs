//! Handing a request to a method that answers it on the spot.

use crate::forge::api::Answer;
use crate::forge::server::State;
use actix_web::{web, HttpRequest};
use std::future::{ready, Ready};

/// The two shapes of a route: one that reads, and one with a body.
pub(super) struct Routing;

impl Routing {
    pub(super) fn read<Names: 'static>(
        answer: fn(&HttpRequest, &Names, &State) -> Answer,
    ) -> impl Fn(HttpRequest, web::Path<Names>, web::Data<State>) -> Ready<Answer> + Clone {
        move |req, names, state| ready(answer(&req, &names, &state))
    }

    pub(super) fn write<Names: 'static, Body: 'static>(
        answer: fn(&HttpRequest, &Names, &Body, &State) -> Answer,
    ) -> impl Fn(HttpRequest, web::Path<Names>, web::Json<Body>, web::Data<State>) -> Ready<Answer> + Clone
    {
        move |req, names, body, state| ready(answer(&req, &names, &body, &state))
    }
}
