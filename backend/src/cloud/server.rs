//! One listener for every way into the cloud.
//!
//! nginx sends here `/remote.php/`, `/status.php`, `/ocs/`, `/index.php/`,
//! `/cloud/api/` and a knowledge base's `/kb/api/` (`modules/cloud.nix`).
//! On the box the listener is a Unix socket only nginx may open, which is
//! what makes the person nginx names in `X-Losos-Cloud-User` believable; a
//! TCP listener (tests, a developer's machine) believes the header only
//! when told to.

use crate::cloud::auth::{Refusal, Who, EMAIL_HEADER, NAME_HEADER, USER_HEADER};
use crate::cloud::{api, dav, nc, Cloud};
use actix_web::http::{header, StatusCode};
use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;

pub enum Listen {
    Unix(PathBuf),
    Tcp(String),
}

pub struct Options {
    pub listen: Listen,
    /// Believe `X-Losos-Cloud-User`. Always on for a Unix socket.
    pub trust_header: bool,
    pub workers: usize,
}

struct State {
    cloud: Arc<Cloud>,
    trust_header: bool,
}

/// A header as UTF-8. `to_str` would refuse any non-ASCII byte, and nginx
/// passes a person's name ("Eva Kováč") as the UTF-8 it is.
fn header_value<'a>(req: &'a HttpRequest, name: &str) -> Option<&'a str> {
    req.headers()
        .get(name)
        .and_then(|v| std::str::from_utf8(v.as_bytes()).ok())
}

/// A browser request from another site, which must not act on the person's
/// session: an unsafe method whose `Origin` is not this host.
pub(crate) fn cross_site(req: &HttpRequest) -> bool {
    let safe = matches!(
        req.method().as_str(),
        "GET" | "HEAD" | "OPTIONS" | "PROPFIND" | "REPORT" | "SEARCH"
    );
    if safe {
        return false;
    }
    let Some(origin) = header_value(req, "origin") else {
        return false;
    };
    let host = header_value(req, "host").unwrap_or_default();
    let origin_host = origin
        .split_once("://")
        .map_or(origin, |(_, h)| h)
        .trim_end_matches('/');
    origin == "null" || !origin_host.eq_ignore_ascii_case(host)
}

fn identify(state: &State, req: &HttpRequest) -> Result<Who, Refusal> {
    let trusted = |name| {
        if state.trust_header {
            header_value(req, name)
        } else {
            None
        }
    };
    state.cloud.auth.identify(
        &state.cloud.store,
        trusted(USER_HEADER),
        trusted(NAME_HEADER),
        trusted(EMAIL_HEADER),
        header_value(req, "authorization"),
    )
}

fn unauthorized(req: &HttpRequest, refusal: &Refusal) -> HttpResponse {
    let path = req.path();
    let message = match refusal {
        Refusal::Throttled => "too many wrong passwords, wait a few minutes",
        _ => "sign in with your LosOS Login name and password, or an app password",
    };
    if path.starts_with("/ocs/") {
        let mut r = nc::ocs(
            req,
            StatusCode::UNAUTHORIZED,
            message,
            &serde_json::Value::Null,
        );
        r.headers_mut().insert(
            header::WWW_AUTHENTICATE,
            header::HeaderValue::from_static("Basic realm=\"LosOS Cloud\", charset=\"UTF-8\""),
        );
        return r;
    }
    if path.starts_with("/cloud/api") {
        return api::error(StatusCode::UNAUTHORIZED, "signIn", message);
    }
    let mut r = dav::dav_error(
        StatusCode::UNAUTHORIZED,
        "Sabre\\DAV\\Exception\\NotAuthenticated",
        message,
    );
    // Only on the WebDAV paths: a browser that is shown this on a page would
    // pop its own password box over LosOS Login.
    r.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        header::HeaderValue::from_static("Basic realm=\"LosOS Cloud\", charset=\"UTF-8\""),
    );
    r
}

/// Where Nextcloud used to answer on the box. nginx strips it and says so in
/// [`PREFIX_HEADER`], so an app set up against the old address keeps
/// working: the hrefs it gets back carry the prefix it sent.
pub const OLD_PREFIX: &str = "/nextcloud";
pub const PREFIX_HEADER: &str = "x-losos-cloud-prefix";

async fn handle(req: HttpRequest, body: web::Payload, state: web::Data<State>) -> HttpResponse {
    let prefixed = state.trust_header && header_value(&req, PREFIX_HEADER) == Some(OLD_PREFIX);
    let resp = Routing::route(req, body, state).await;
    if prefixed {
        with_old_prefix(resp).await
    } else {
        resp
    }
}

/// Put the old prefix in front of every href of a multistatus.
async fn with_old_prefix(resp: HttpResponse) -> HttpResponse {
    let xml = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("xml"));
    if !xml {
        return resp;
    }
    let (head, body) = resp.into_parts();
    let Ok(bytes) = actix_web::body::to_bytes(body).await else {
        return HttpResponse::InternalServerError().finish();
    };
    let text = String::from_utf8_lossy(&bytes).replace(
        "<d:href>/remote.php/",
        &format!("<d:href>{OLD_PREFIX}/remote.php/"),
    );
    let mut out = head.set_body(text);
    out.headers_mut().remove(header::CONTENT_LENGTH);
    out.map_into_boxed_body()
}

mod nextcloud;
mod routing;
use routing::Routing;

/// The person behind a request, for routes outside [`handle`]
/// (`extensions::scopes`): the same check, and the same 401 for nobody.
impl actix_web::FromRequest for Who {
    type Error = actix_web::Error;
    type Future = std::future::Ready<Result<Who, actix_web::Error>>;

    fn from_request(req: &HttpRequest, _: &mut actix_web::dev::Payload) -> Self::Future {
        let result = match req.app_data::<web::Data<State>>() {
            Some(state) => identify(state, req).map_err(|refusal| {
                actix_web::error::InternalError::from_response(
                    "unauthorized",
                    unauthorized(req, &refusal),
                )
                .into()
            }),
            None => Err(actix_web::error::ErrorInternalServerError("no cloud state")),
        };
        std::future::ready(result)
    }
}

/// The routes, for the real server and for tests.
pub fn configure(
    cloud: Arc<Cloud>,
    trust_header: bool,
) -> impl Fn(&mut web::ServiceConfig) + Clone + Send + 'static {
    let shared = web::Data::new(cloud.clone());
    let state = web::Data::new(State {
        cloud,
        trust_header,
    });
    move |cfg: &mut web::ServiceConfig| {
        cfg.app_data(state.clone()).app_data(shared.clone());
        crate::cloud::extensions::scopes(cfg, &state.cloud);
        cfg.default_service(web::to(handle));
    }
}

/// Serve until the process is told to stop.
/// # Errors
/// When the work it names fails; the error says why.
pub async fn serve(cloud: Arc<Cloud>, opts: Options) -> std::io::Result<()> {
    let trust_header = opts.trust_header || matches!(opts.listen, Listen::Unix(_));
    let routes = configure(cloud.clone(), trust_header);
    // The chores, hourly.
    {
        let cloud = cloud.clone();
        std::thread::spawn(move || loop {
            cloud.housekeeping();
            std::thread::sleep(std::time::Duration::from_secs(3600));
        });
    }
    let server = HttpServer::new(move || App::new().configure(routes.clone()))
        .workers(opts.workers.max(1))
        // Sync runs keep a connection for a long time.
        .keep_alive(std::time::Duration::from_secs(75))
        .client_request_timeout(std::time::Duration::from_secs(60));
    match opts.listen {
        Listen::Unix(path) => {
            let _ = std::fs::remove_file(&path);
            let s = server.bind_uds(&path)?;
            // nginx is in the socket's group (modules/cloud.nix); nobody
            // else may connect.
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o660))?;
            s.run().await
        }
        Listen::Tcp(addr) => server.bind(addr)?.run().await,
    }
}

#[cfg(test)]
mod tests;
