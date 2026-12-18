//! The second step's form: a code from the authenticator app, posted to
//! `/auth/second` and checked against the session the password began.

use super::super::http::Asked;
use super::super::redirect::Target;
use super::super::second_step::Waiting;
use super::super::service::Service;
use super::second_markup::{SecondNotice, SecondPage};
use super::SignInPage;
use actix_web::{web, HttpRequest, HttpResponse, HttpResponseBuilder};
use serde::Deserialize;

/// The form.
#[derive(Debug, Deserialize)]
pub struct SecondForm {
    code: String,
    #[serde(default)]
    rd: Option<String>,
}

impl SignInPage {
    /// The second step's page for `waiting`.
    pub(super) fn second_step(
        builder: HttpResponseBuilder,
        host: &str,
        target: Option<String>,
        waiting: &Waiting,
        notice: Option<SecondNotice>,
    ) -> HttpResponse {
        let page = SecondPage {
            host: host.to_owned(),
            target,
            name: waiting.name.clone(),
            app: waiting.app,
            passkeys: waiting.passkeys,
            notice,
        };
        Self::html(builder, page.render())
    }

    /// The sign-in page's address, which shows the second step, keeping
    /// where the person was going.
    #[must_use]
    pub fn second_address(target: Option<&Target>) -> String {
        target.map_or_else(
            || "/auth/".to_owned(),
            |t| {
                let wanted = percent_encoding::utf8_percent_encode(
                    t.as_str(),
                    percent_encoding::NON_ALPHANUMERIC,
                );
                format!("/auth/?rd={wanted}")
            },
        )
    }

    /// Check the code and go on, or show the step again with a notice.
    pub async fn submit_second(
        req: HttpRequest,
        form: web::Form<SecondForm>,
        service: web::Data<Service>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let SecondForm { code, rd } = form.into_inner();
        let target = rd.as_deref().and_then(|t| Target::check(t, &asked.host));
        let Some(token) = asked.token.clone() else {
            return Self::guarded(HttpResponse::SeeOther())
                .insert_header(("Location", "/auth/"))
                .finish();
        };
        let same = Self::same_site(&req, &asked.host);
        let address = asked.address.clone();
        let outcome = web::block(move || {
            let now = Asked::now();
            let passed = same && service.second_by_app(&token, &code, &address, now).is_ok();
            (passed, service.waiting(&token, now))
        })
        .await;
        let (passed, waiting) = outcome.unwrap_or((false, None));
        if passed {
            return Self::guarded(HttpResponse::SeeOther())
                .insert_header(("Location", Self::after(target.as_ref())))
                .finish();
        }
        let Some(waiting) = waiting else {
            return Self::guarded(HttpResponse::SeeOther())
                .insert_header(("Location", "/auth/"))
                .finish();
        };
        let (status, notice) = if same {
            (HttpResponse::Unauthorized(), SecondNotice::Refused)
        } else {
            (HttpResponse::Forbidden(), SecondNotice::Foreign)
        };
        let target = target.map(|t| t.as_str().to_owned());
        Self::second_step(status, &asked.host, target, &waiting, Some(notice))
    }
}
