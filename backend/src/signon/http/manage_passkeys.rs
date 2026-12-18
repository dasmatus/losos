//! Adding and removing a passkey over JSON, at Authelia's paths:
//! `secondfactor/webauthn/credential/register` and `.../credential/{id}`.

use super::super::service::Service;
use super::manage::{Api, NewPasskey};
use actix_web::{web, HttpRequest, HttpResponse};

impl Api {
    /// Options to add a passkey.
    pub(super) async fn begin_passkey(
        req: HttpRequest,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let options = Self::run(&req, service, true, |s, token, asked, now| {
            s.begin_passkey(token, &asked.host, now)
        })
        .await;
        options.map_or_else(|e| *e, |options| Self::done(Some(options)))
    }

    /// Keep a new passkey.
    pub(super) async fn finish_passkey(
        req: HttpRequest,
        body: web::Json<NewPasskey>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let NewPasskey {
            description,
            response,
        } = body.into_inner();
        let kept = Self::run(&req, service, true, move |s, token, asked, now| {
            s.finish_passkey(
                token,
                &asked.host,
                &description,
                &response,
                &asked.address,
                now,
            )
        })
        .await;
        kept.map_or_else(|e| *e, |()| Self::done(None))
    }

    /// Remove a passkey.
    pub(super) async fn remove_passkey(
        req: HttpRequest,
        id: web::Path<String>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let id = id.into_inner();
        let gone = Self::run(&req, service, true, move |s, token, asked, now| {
            s.remove_passkey(token, &id, &asked.address, now)
        })
        .await;
        gone.map_or_else(|e| *e, |()| Self::done(None))
    }
}
