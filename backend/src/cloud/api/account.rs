//! The person's own corner of `/cloud/api/`: who they are, the trash, the
//! devices signed in with app passwords and the previews.

use super::{error, json_body, ok, param, store_error, Call};
use crate::cloud::auth::Via;
use crate::cloud::store::StoreError;
use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Id {
    id: i64,
}

#[derive(Deserialize)]
struct Client {
    #[serde(default)]
    client: String,
}

impl Call<'_> {
    /// `me`, `trash…`, `devices…`, `connect…` and `preview/<id>`.
    pub(super) async fn account(
        &self,
        segs: &[&str],
        body: web::Payload,
    ) -> Result<HttpResponse, web::Payload> {
        let Call {
            cloud, who, login, ..
        } = *self;
        let store = &cloud.store;
        Ok(match (self.method, segs) {
            ("GET", ["me"]) => {
                let used = store.used(login).unwrap_or(0);
                ok(json!({
                    "login": login,
                    "name": who.name(),
                    "email": who.email(),
                    "used": used,
                    "free": store.free(),
                    "product": cloud.config.product,
                }))
            }
            ("GET", ["trash"]) => match store.trash(login) {
                Ok(t) => ok(json!({ "entries": t, "days": cloud.config.trash_days })),
                Err(e) => store_error(&e),
            },
            ("POST", ["trash", "restore"]) => {
                let b: Id = match json_body(body).await {
                    Ok(b) => b,
                    Err(r) => return Ok(*r),
                };
                match store.restore(login, b.id, None) {
                    Ok(e) => ok(e),
                    Err(e) => store_error(&e),
                }
            }
            ("POST", ["trash", "delete"]) => {
                let b: Id = match json_body(body).await {
                    Ok(b) => b,
                    Err(r) => return Ok(*r),
                };
                match store.purge(login, b.id) {
                    Ok(()) => HttpResponse::NoContent().finish(),
                    Err(e) => store_error(&e),
                }
            }
            ("POST", ["trash", "empty"]) => match store.empty_trash(login) {
                Ok(n) => ok(json!({ "deleted": n })),
                Err(e) => store_error(&e),
            },
            _ => return self.devices(segs, body).await,
        })
    }

    /// The devices signed in with app passwords, how they connect, and previews.
    pub(super) async fn devices(
        &self,
        segs: &[&str],
        body: web::Payload,
    ) -> Result<HttpResponse, web::Payload> {
        let Call {
            req,
            cloud,
            who,
            login,
            ..
        } = *self;
        let store = &cloud.store;
        Ok(match (self.method, segs) {
            ("GET", ["devices"]) => match crate::cloud::auth::Auth::app_passwords(store, login) {
                Ok(d) => ok(json!({ "devices": d })),
                Err(e) => store_error(&e),
            },
            ("DELETE", ["devices", id]) => match id.parse::<i64>() {
                Ok(id) => match crate::cloud::auth::Auth::revoke(store, login, id) {
                    Ok(true) => HttpResponse::NoContent().finish(),
                    Ok(false) => store_error(&StoreError::NotFound),
                    Err(e) => store_error(&e),
                },
                Err(_) => store_error(&StoreError::NotFound),
            },
            ("GET", ["connect", token]) => match crate::cloud::auth::Auth::flow(store, token) {
                Ok(Some(f)) => ok(json!({
                    "client": f.client(),
                    "created": f.created(),
                    "granted": f.granted().is_some(),
                })),
                Ok(None) => store_error(&StoreError::NotFound),
                Err(e) => store_error(&e),
            },
            // Granted by a person signed in through LosOS Login, never by an
            // app password: one device must not mint another behind the owner's
            // back, which revoking the first would then leave working.
            ("POST", ["connect", _]) if matches!(*who.via(), Via::AppPassword(_)) => error(
                StatusCode::FORBIDDEN,
                "appPassword",
                "already an app password",
            ),
            ("POST", ["connect", token]) => match cloud.auth.grant_flow(store, token, who) {
                Ok(true) => ok(json!({ "granted": true })),
                Ok(false) => store_error(&StoreError::NotFound),
                Err(e) => store_error(&e),
            },
            // Login Flow v1: the phone app's web view is on the connect page,
            // signed in, and takes the password from the nc:// address the page
            // goes to next. Never for a request that is itself an app.
            ("POST", ["connect-v1"]) => {
                if matches!(*who.via(), Via::AppPassword(_)) {
                    return Ok(error(
                        StatusCode::FORBIDDEN,
                        "appPassword",
                        "already an app password",
                    ));
                }
                let b: Client = match json_body(body).await {
                    Ok(b) => b,
                    Err(r) => return Ok(*r),
                };
                let client = crate::cloud::nc::device_name(&b.client);
                match cloud.auth.new_app_password(store, login, &client) {
                    Ok((_, pw)) => ok(json!({
                        "server": crate::cloud::nc::origin(req),
                        "login": login,
                        "appPassword": pw,
                    })),
                    Err(e) => store_error(&e),
                }
            }
            ("GET", ["preview", id]) => {
                let Ok(id) = id.parse::<i64>() else {
                    return Ok(store_error(&StoreError::NotFound));
                };
                let size = param(req, "size")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(256u32);
                crate::cloud::preview::serve(req, cloud, login, id, size)
            }
            _ => return Err(body),
        })
    }
}
