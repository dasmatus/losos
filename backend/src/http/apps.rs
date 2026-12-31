//! Installing an app from a Compose file.

// `crate::apps` holds the rules. HTTP-only, like the market: the page is the
// only caller.

use crate::apps::{AppEditor, ComposeRequest};
use crate::compose::AppSource;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_wire_core::field::Field;

/// Installing an app from a Compose file.
pub(in crate::http) struct AppRoutes;

impl AppRoutes {
    /// `GET /api/apps`: what is installed, and whether anything can be.
    pub(in crate::http) async fn get_apps(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/apps", false, || {
            Reply::run(&api, crate::apps::cmd_apps)
        })
        .await
    }

    /// `POST /api/apps/compose` `{release, title?, compose, files?, revision?}`: install an
    /// app from a Compose file (the LosOS app format), or change one installed
    /// that way under the same name.
    pub(in crate::http) async fn post_app_compose(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/apps/compose", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match ComposeRequest::parse(&doc) {
                Ok(request) => Reply::run(&api, |b| crate::apps::cmd_app_compose(b, &request)),
                Err(e) => Reply::error_response(&e.into()),
            }
        })
        .await
    }

    /// `GET /api/apps/compose/{release}`: an app's Compose file and the files
    /// beside it. They can hold passwords, so whoever may only look at the
    /// box's settings does not get them.
    pub(in crate::http) async fn get_app_compose(
        api: web::Data<Api>,
        req: HttpRequest,
        release: web::Path<String>,
    ) -> HttpResponse {
        let route = "/api/apps/compose/{release}";
        Guard::guarded_as(&api, &req, route, false, |who| {
            let person = who.person();
            if person.is_some_and(|person| !crate::sections::allows(person, "POST", "apps")) {
                return Reply::err(
                    StatusCode::FORBIDDEN,
                    "Only people who may change apps can read their Compose files.",
                );
            }
            Reply::run(&api, |b| AppEditor::new(&release).open(b))
        })
        .await
    }

    /// `POST /api/apps/check` `{release, compose, files?}`: whether the box
    /// would run this Compose file. Nothing is saved.
    pub(in crate::http) async fn post_app_check(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/apps/check", false, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let release = Field::text(&doc, "release").unwrap_or_default();
            Self::checked(&api, &doc, |b, source| {
                AppEditor::new(&release).check(b, source)
            })
        })
        .await
    }

    /// The answer to a check of the Compose file in `doc`.
    pub(in crate::http) fn checked(
        api: &Api,
        doc: &serde_json::Value,
        check: impl FnOnce(&mut dyn crate::losos::Losos, &AppSource) -> anyhow::Result<Option<u16>>,
    ) -> HttpResponse {
        Reply::run(api, |b| {
            let checked = match ComposeRequest::source_of(doc) {
                Ok(source) => check(b, &source),
                Err(refused) => Err(refused.into()),
            };
            AppEditor::verdict(checked)
        })
    }

    /// `POST /api/apps/remove` `{release}`.
    pub(in crate::http) async fn post_app_remove(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/apps/remove", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            match Field::text(&doc, "release") {
                Some(release) => Reply::run(&api, |b| crate::apps::cmd_app_remove(b, &release)),
                None => Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"release": "<name>"}"#,
                ),
            }
        })
        .await
    }
}
