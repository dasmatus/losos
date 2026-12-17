//! The JSON API under `/cloud/api/`, for the web app at `/cloud/`.
//!
//! Plain JSON in and out, one call per thing the app does; uploads and
//! downloads stream. Every call is the signed-in person's own: paths are
//! relative to their home, and nothing here can name another person's file.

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

/// `PUT /files/content?pack=1`: the body is a new LosOS Office document's
/// MDX and `path` names its packed file (`.paperx`, `.slidesx`, `.tmpltx`).
/// The box packs it, so a new document is one file from the start and its
/// pictures go inside it. The page has no xz of its own to do this.
async fn pack_upload(
    cloud: &Cloud,
    login: &str,
    path: &str,
    temp: tempfile::NamedTempFile,
) -> Result<(tempfile::NamedTempFile, String), Box<HttpResponse>> {
    use crate::office::archive::{pack_plain, Kind, MAX_DOCUMENT};
    let name = path.rsplit('/').next().unwrap_or(path);
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return Err(Box::new(error(
            StatusCode::BAD_REQUEST,
            "badName",
            "not a packed document",
        )));
    };
    let Some(kind) = Kind::from_ext(ext) else {
        return Err(Box::new(error(
            StatusCode::BAD_REQUEST,
            "badName",
            "not a packed document",
        )));
    };
    let bytes = std::fs::read(temp.path()).map_err(|e| store_error(&StoreError::from(e)))?;
    drop(temp);
    if bytes.len() > MAX_DOCUMENT {
        return Err(Box::new(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "tooLarge",
            "the document is too large",
        )));
    }
    let Ok(document) = String::from_utf8(bytes) else {
        return Err(Box::new(error(
            StatusCode::BAD_REQUEST,
            "badBody",
            "the document is not UTF-8",
        )));
    };
    let stem = stem.to_owned();
    let packed = web::block(move || pack_plain(kind, &stem, &document, &mut |_| None))
        .await
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "packing failed",
            )
        })?
        .map_err(|e| error(StatusCode::BAD_REQUEST, "badBody", &e.to_string()))?;
    let mut out = cloud.store.temp_file(login).map_err(|e| store_error(&e))?;
    std::io::Write::write_all(&mut out, &packed).map_err(|e| store_error(&StoreError::from(e)))?;
    Ok((out, crate::cloud::util::sha1_hex(&packed)))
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
