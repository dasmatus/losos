//! `/auth/device`, where a person approves or denies a device code: the
//! `verification_uri` the device shows. It needs a LosOS Login session; the
//! form posts back here with the sign-in page's same-site check.

use super::policy::Approval;
use super::screen::Screen;
use super::Oauth;
use crate::signon::http::Asked;
use crate::signon::page::SignInPage;
use crate::signon::rules::Level;
use crate::signon::service::Service;
use actix_web::{web, HttpRequest, HttpResponse, HttpResponseBuilder};
use serde::Deserialize;

/// The page's query.
#[derive(Debug, Default, Deserialize)]
pub struct Code {
    #[serde(default)]
    user_code: Option<String>,
}

/// The page's form.
#[derive(Debug, Deserialize)]
pub struct Choice {
    user_code: String,
    verdict: String,
}

/// The approval page's handlers.
pub struct DevicePage;

impl DevicePage {
    /// Register `GET` and `POST /auth/device`.
    pub fn register(cfg: &mut web::ServiceConfig) {
        cfg.route("/auth/device", web::get().to(Self::show))
            .route("/auth/device", web::post().to(Self::submit));
    }

    fn html(builder: HttpResponseBuilder, screen: &Screen, host: &str) -> HttpResponse {
        SignInPage::guarded(builder)
            .content_type("text/html; charset=utf-8")
            .body(screen.render(host))
    }

    fn away(to: &str) -> HttpResponse {
        SignInPage::guarded(HttpResponse::SeeOther())
            .insert_header(("Location", to))
            .finish()
    }

    /// This page again with `code`, for the way back after signing in.
    fn back(code: &str) -> String {
        let code: String = url::form_urlencoded::byte_serialize(code.as_bytes()).collect();
        if code.is_empty() {
            "/auth/device".to_owned()
        } else {
            format!("/auth/device?user_code={code}")
        }
    }

    /// The signed-in person who may approve and their session's level, or the answer to give instead.
    async fn gate(
        asked: &Asked,
        service: web::Data<Service>,
        back: &str,
    ) -> Result<(String, Level), Box<HttpResponse>> {
        let token = asked.token().clone();
        let verdict =
            web::block(move || service.check(token.as_ref(), "/auth/device", Asked::now()))
                .await
                .map_err(|_| Box::new(HttpResponse::ServiceUnavailable().finish()))?;
        let (Some(person), Some(session)) = (verdict.person(), verdict.session()) else {
            return Err(Box::new(Self::away(&Approval::sign_in(back))));
        };
        match Approval::of(person.groups(), session.level()) {
            Approval::Allowed => Ok((person.name().clone(), session.level())),
            Approval::Locked => Err(Box::new(Self::html(
                HttpResponse::Forbidden(),
                &Screen::Locked,
                asked.host(),
            ))),
            Approval::SecondStep => Err(Box::new(Self::away(&Approval::second_step(back)))),
        }
    }

    /// The client and the code, or a box to type the code into.
    pub async fn show(
        req: HttpRequest,
        query: web::Query<Code>,
        service: web::Data<Service>,
        oauth: web::Data<Oauth>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        let typed = query.into_inner().user_code.unwrap_or_default();
        if let Err(answer) = Self::gate(&asked, service, &Self::back(&typed)).await {
            return *answer;
        }
        let given = !typed.is_empty();
        let waiting = web::block(move || oauth.waiting(&typed, Asked::now()))
            .await
            .ok()
            .flatten();
        let screen = waiting.map_or(Screen::Enter { unknown: given }, Screen::Ask);
        Self::html(HttpResponse::Ok(), &screen, asked.host())
    }

    /// Keep the person's answer.
    pub async fn submit(
        req: HttpRequest,
        form: web::Form<Choice>,
        service: web::Data<Service>,
        oauth: web::Data<Oauth>,
    ) -> HttpResponse {
        let asked = Asked::of(&req);
        if !SignInPage::same_site(&req, asked.host()) {
            return Self::html(HttpResponse::Forbidden(), &Screen::Foreign, asked.host());
        }
        let Choice { user_code, verdict } = form.into_inner();
        let (name, level) = match Self::gate(&asked, service, &Self::back(&user_code)).await {
            Ok(who) => who,
            Err(answer) => return *answer,
        };
        let approve = verdict == "approve";
        let kept = web::block(move || {
            let now = Asked::now();
            let waiting = oauth.waiting(&user_code, now)?;
            oauth
                .decide(&user_code, (&name, level), approve, now)
                .then(|| waiting.client_name().clone())
        })
        .await
        .ok()
        .flatten();
        let screen = match kept {
            Some(client) => Screen::Done {
                client,
                approved: approve,
            },
            None => Screen::Enter { unknown: true },
        };
        Self::html(HttpResponse::Ok(), &screen, asked.host())
    }
}
