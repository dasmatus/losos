//! Uploading and removing one's own picture and banner.

use crate::http::account::profiles::ProfileRoutes;
use crate::http::guard::Guard;
use crate::http::profile_page::ProfilePage;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Uploading and removing one's own picture and banner.
pub(in crate::http) struct ProfileImages;

impl ProfileImages {
    fn own_image_route(kind: crate::profiles::Kind) -> &'static str {
        match kind {
            crate::profiles::Kind::Picture => "/api/account/picture",
            crate::profiles::Kind::Banner => "/api/account/banner",
        }
    }

    /// How many uploads are decoded and encoded at once. The work runs on the
    /// blocking pool, never on a worker that answers requests, and a few
    /// people uploading 8 MiB photos together wait their turn rather than take
    /// every core of a small box.
    pub(in crate::http) fn image_jobs() -> usize {
        2
    }

    /// `PUT /api/account/{picture,banner}`: the caller's own. The body is the
    /// picture's bytes; their type is read off the bytes.
    async fn put_own_image(
        api: web::Data<Api>,
        req: HttpRequest,
        kind: crate::profiles::Kind,
        body: web::Bytes,
    ) -> HttpResponse {
        // The guard first, so nobody unsigned makes the box decode anything.
        let mut caller = None;
        let refused = Guard::guarded_as(&api, &req, Self::own_image_route(kind), true, |who| {
            let Some(person) = who.person() else {
                return Reply::err(
                    StatusCode::CONFLICT,
                    "the spare key has no account of its own",
                );
            };
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            caller = Some(person.clone());
            HttpResponse::Ok().finish()
        })
        .await;
        let Some(person) = caller else {
            return refused;
        };
        let normalized = {
            let Ok(_turn) = api.image_jobs.acquire().await else {
                return Reply::err(StatusCode::SERVICE_UNAVAILABLE, "lososd is stopping");
            };
            match web::block(move || crate::profiles::normalize(kind, &body)).await {
                Ok(done) => done,
                Err(e) => {
                    return Reply::error_response(&anyhow::anyhow!("decoding the picture: {e}"))
                }
            }
        };
        let stored = normalized.and_then(|picture| {
            api.profiles
                .put_normalized(person.name(), kind, picture, || {
                    ProfileRoutes::still_listed(&api, person.name())
                })
        });
        match stored {
            Ok(_) => ProfilePage::own(&api, &person),
            Err(e) => Reply::error_response(&e),
        }
    }

    /// `DELETE /api/account/{picture,banner}`: the caller's own.
    async fn delete_own_image(
        api: &Api,
        req: &HttpRequest,
        kind: crate::profiles::Kind,
    ) -> HttpResponse {
        Guard::guarded_as(api, req, Self::own_image_route(kind), true, |who| {
            let Some(person) = who.person() else {
                return Reply::err(
                    StatusCode::CONFLICT,
                    "the spare key has no account of its own",
                );
            };
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            match api.profiles.remove_image(person.name(), kind) {
                Ok(_) => ProfilePage::own(api, person),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    pub(in crate::http) async fn put_account_picture(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::put_own_image(api, req, crate::profiles::Kind::Picture, body).await
    }

    pub(in crate::http) async fn delete_account_picture(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Self::delete_own_image(&api, &req, crate::profiles::Kind::Picture).await
    }

    pub(in crate::http) async fn put_account_banner(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Self::put_own_image(api, req, crate::profiles::Kind::Banner, body).await
    }

    pub(in crate::http) async fn delete_account_banner(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Self::delete_own_image(&api, &req, crate::profiles::Kind::Banner).await
    }
}
