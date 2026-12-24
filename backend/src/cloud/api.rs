//! The routes under `/cloud/api/`, which the GraphQL fields call. From
//! outside only those in `graphql-cloud/kept.json` answer. JSON in and out;
//! uploads and downloads stream. Every call is the signed-in person's own:
//! paths are relative to their home, and nothing here can name another
//! person's file.

use crate::cloud::auth::Who;
use crate::cloud::dav::read_body;
use crate::cloud::store::{clean_path, Entry, StoreError};
use crate::cloud::Cloud;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;

const MAX_JSON: usize = 1 << 20;

pub(crate) fn error(status: StatusCode, code: &str, message: &str) -> HttpResponse {
    HttpResponse::build(status).json(json!({ "error": message, "code": code }))
}

/// 423 when a `WebDAV` client's lock covers one of `paths`: the web app's
/// changes respect the desktop client's locks as `WebDAV`'s own do.
fn locked(cloud: &Cloud, login: &str, paths: &[&str]) -> Option<HttpResponse> {
    paths
        .iter()
        .any(|p| cloud.locks.touches(login, p))
        .then(|| {
            error(
                StatusCode::LOCKED,
                "locked",
                "another app has this file locked",
            )
        })
}
pub fn store_error(e: &StoreError) -> HttpResponse {
    let (status, code) = match e {
        StoreError::NotFound => (StatusCode::NOT_FOUND, "notFound"),
        StoreError::Exists => (StatusCode::CONFLICT, "exists"),
        StoreError::Conflict => (StatusCode::CONFLICT, "conflict"),
        StoreError::Precondition => (StatusCode::PRECONDITION_FAILED, "exists"),
        StoreError::BadName => (StatusCode::BAD_REQUEST, "badName"),
        StoreError::Loop => (StatusCode::BAD_REQUEST, "loop"),
        StoreError::Full => (StatusCode::INSUFFICIENT_STORAGE, "full"),
        StoreError::Io(err) => {
            tracing::warn!("cloud: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "internal")
        }
        StoreError::Db(err) => {
            tracing::warn!("cloud: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "internal")
        }
    };
    error(status, code, &e.to_string())
}

fn query(req: &HttpRequest) -> Vec<(String, String)> {
    url::form_urlencoded::parse(req.query_string().as_bytes())
        .into_owned()
        .collect()
}

fn param(req: &HttpRequest, name: &str) -> Option<String> {
    query(req)
        .into_iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v)
}

fn path_param(req: &HttpRequest) -> Result<String, Box<HttpResponse>> {
    clean_path(&param(req, "path").unwrap_or_default()).map_err(|e| Box::new(store_error(&e)))
}

pub(crate) async fn json_body<T: for<'de> Deserialize<'de>>(
    body: web::Payload,
) -> Result<T, Box<HttpResponse>> {
    let bytes = read_body(body, MAX_JSON).await?;
    serde_json::from_slice(&bytes)
        .map_err(|e| Box::new(error(StatusCode::BAD_REQUEST, "badRequest", &e.to_string())))
}

fn ok<T: serde::Serialize>(v: T) -> HttpResponse {
    HttpResponse::Ok().json(v)
}

mod account;
mod content;
mod files;
mod packing;

/// One call to `/cloud/api/…`, as each group of routes sees it.
#[derive(Clone, Copy)]
struct Call<'a> {
    req: &'a HttpRequest,
    cloud: &'a Cloud,
    who: &'a Who,
    login: &'a str,
    method: &'a str,
}

/// One call to `/cloud/api/…`.
pub async fn handle(
    req: &HttpRequest,
    cloud: &Cloud,
    who: &Who,
    body: web::Payload,
) -> HttpResponse {
    let login = who.login.as_str();
    if let Err(e) = cloud.store.ensure_home(login) {
        return store_error(&e);
    }
    let rest = req
        .path()
        .trim_start_matches("/cloud/api")
        .trim_matches('/');
    let segs: Vec<&str> = if rest.is_empty() {
        Vec::new()
    } else {
        rest.split('/').collect()
    };
    let method = req.method().as_str();
    let call = Call {
        req,
        cloud,
        who,
        login,
        method,
    };
    let body = match call.files(&segs, body).await {
        Ok(r) => return r,
        Err(b) => b,
    };
    let body = match call.content(&segs, body).await {
        Ok(r) => return r,
        Err(b) => b,
    };
    match call.account(&segs, body).await {
        Ok(r) => r,
        Err(body) => crate::cloud::extensions::api(req, cloud, who, &segs, body).await,
    }
}

fn list(r: Result<Vec<Entry>, StoreError>) -> HttpResponse {
    match r {
        Ok(entries) => ok(json!({ "entries": entries })),
        Err(e) => store_error(&e),
    }
}
