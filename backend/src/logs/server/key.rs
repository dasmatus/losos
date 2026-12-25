//! `POST /basic/settings/logs/key`: signing in with the spare key, without
//! JavaScript and without lososd.

use super::page::LogPage;
use super::Reader;
use crate::logs::lososd::Answer;
use actix_web::http::{header, StatusCode};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_logs_core::KeyForm;
use std::time::Duration;

/// The form's route.
pub(super) struct KeyPage;

impl KeyPage {
    pub(super) async fn sign_in(
        reader: web::Data<Reader>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        if !KeyForm::from_here(Reader::header(&req, "sec-fetch-site")) {
            return Reader::no_store(HttpResponse::Forbidden()).body("cross-site\n");
        }
        let form = KeyForm::read(url::form_urlencoded::parse(&body));
        if let Some(cookie) = form.cookie(reader.gate().key().as_ref()) {
            return Reader::no_store(HttpResponse::SeeOther())
                .insert_header((header::LOCATION, form.next()))
                .insert_header((header::SET_COOKIE, cookie))
                .finish();
        }
        // A second for each wrong key, so nobody tries many.
        actix_web::rt::time::sleep(Duration::from_secs(1)).await;
        let screen = LogPage::screen(&reader, &req).at(form.next());
        let login = reader.gate().identity() && Self::lososd_is_up(&reader).await;
        LogPage::html(StatusCode::UNAUTHORIZED, screen.sign_in(login, true))
    }

    async fn lososd_is_up(reader: &web::Data<Reader>) -> bool {
        let up = Reader::blocking(reader, |reader| {
            let lososd = reader.lososd.as_ref();
            lososd.is_some_and(|lososd| lososd.get("/api/health", &[]) != Answer::Down)
        });
        up.await.unwrap_or(false)
    }
}
