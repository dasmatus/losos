//! The app API the sync apps need before they get to `WebDAV`: discovery,
//! sign-in and the account.
//!
//!   * `GET /status.php` says a server is here and which version it speaks;
//!   * `GET /ocs/v{1,2}.php/cloud/capabilities` says what it can do, and the
//!     apps turn their features on and off by it;
//!   * Login Flow v2: `POST /index.php/login/v2` starts a sign-in, the app
//!     opens the browser at the address it gets back, the person allows it
//!     on the web app's connect page, and the app's poll of
//!     `POST /index.php/login/v2/poll` hands over an app password once;
//!   * `GET /ocs/v{1,2}.php/cloud/user` names the account and its quota;
//!   * `GET /ocs/v2.php/core/getapppassword` swaps a real password for an
//!     app password (`losos cloud setup` uses it), and `DELETE
//!     /ocs/v2.php/core/apppassword` is an app signing itself out.
//!
//! OCS answers are XML unless the client asks for JSON with `format=json`
//! or an `Accept` header; v1 always answers 200 with the outcome in
//! `statuscode`, v2 answers with the real HTTP status.

use crate::cloud::auth::{Via, Who};
use crate::cloud::convert::Float;
use crate::cloud::Cloud;
use actix_web::http::StatusCode;
use actix_web::{HttpRequest, HttpResponse};
use losos_cloud_core::nc::{Account, Client, Discovery, Envelope, Flow};
use serde_json::{json, Value};

fn header<'a>(req: &'a HttpRequest, name: &str) -> Option<&'a str> {
    req.headers().get(name).and_then(|v| v.to_str().ok())
}

pub fn status(cloud: &Cloud) -> HttpResponse {
    let server = Discovery {
        product: &cloud.config.product,
    };
    HttpResponse::Ok()
        .insert_header(("Access-Control-Allow-Origin", "*"))
        .json(server.status())
}

pub fn capabilities(cloud: &Cloud) -> Value {
    Discovery {
        product: &cloud.config.product,
    }
    .capabilities()
}

/// An OCS answer: `data` on success, or a failure with `status` and a message.
pub(crate) fn ocs(
    req: &HttpRequest,
    status: StatusCode,
    message: &str,
    data: &Value,
) -> HttpResponse {
    let envelope = Envelope::of(req.path(), req.query_string(), header(req, "accept"));
    let code = status.as_u16();
    // v1 hides every outcome behind a 200.
    let http = if envelope.http(code) == code {
        status
    } else {
        StatusCode::OK
    };
    if envelope.json {
        HttpResponse::build(http).json(envelope.document(code, message, data))
    } else {
        HttpResponse::build(http)
            .content_type("application/xml; charset=utf-8")
            .body(envelope.markup(code, message, data))
    }
}

pub fn user(req: &HttpRequest, cloud: &Cloud, who: &Who) -> HttpResponse {
    let used = cloud.store.used(&who.login).unwrap_or(0);
    let free = cloud.store.free();
    let total = Account::total(used, free);
    let relative = if total > 0 {
        (used.float() / total.float() * 10000.0).round() / 100.0
    } else {
        0.0
    };
    let account = Account {
        login: &who.login,
        name: &who.name,
        email: &who.email,
        last_login: crate::cloud::util::now() * 1000,
        free,
        used,
        relative,
    };
    ocs(req, StatusCode::OK, "", &account.document())
}

/// A name for the Devices list from what the app calls itself.
pub(crate) fn device_name(agent: &str) -> String {
    Client::device_name(agent)
}

/// `getapppassword`: a real password in, an app password out. Refused for
/// a request that already uses an app password.
pub fn get_app_password(req: &HttpRequest, cloud: &Cloud, who: &Who) -> HttpResponse {
    if matches!(who.via, Via::AppPassword(_)) {
        return ocs(
            req,
            StatusCode::FORBIDDEN,
            "already an app password",
            &Value::Null,
        );
    }
    let agent = header(req, "user-agent").unwrap_or("");
    match cloud.auth.device_password(&cloud.store, &who.login, agent) {
        Ok((_, pw)) => ocs(req, StatusCode::OK, "", &json!({ "apppassword": pw })),
        Err(_) => ocs(req, StatusCode::INTERNAL_SERVER_ERROR, "", &Value::Null),
    }
}

/// An app signing out: its own app password goes.
pub fn delete_app_password(req: &HttpRequest, cloud: &Cloud, who: &Who) -> HttpResponse {
    match who.via {
        Via::AppPassword(id) => {
            let _ = crate::cloud::auth::Auth::revoke(&cloud.store, &who.login, id);
            ocs(req, StatusCode::OK, "", &json!([]))
        }
        Via::Header => ocs(req, StatusCode::FORBIDDEN, "no app password", &Value::Null),
    }
}

/// The origin the client reached the box on, for the addresses Login Flow
/// v2 hands back.
pub(crate) fn origin(req: &HttpRequest) -> String {
    Client::origin(header(req, "x-forwarded-proto"), header(req, "host"))
}

pub fn flow_start(req: &HttpRequest, cloud: &Cloud) -> HttpResponse {
    let client = device_name(header(req, "user-agent").unwrap_or(""));
    match crate::cloud::auth::Auth::start_flow(&cloud.store, &client) {
        Ok((poll, login)) => {
            let origin = origin(req);
            HttpResponse::Ok().json(Flow { origin: &origin }.started(&poll, &login))
        }
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

/// The poll, `token=<poll token>` in a form body.
pub fn flow_poll(req: &HttpRequest, cloud: &Cloud, body: &[u8]) -> HttpResponse {
    let token = Flow::token(&String::from_utf8_lossy(body));
    match crate::cloud::auth::Auth::poll_flow(&cloud.store, &token) {
        Ok(Some((login, pw))) => {
            let origin = origin(req);
            HttpResponse::Ok().json(Flow { origin: &origin }.granted(&login, &pw))
        }
        Ok(None) => HttpResponse::NotFound().json(json!([])),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
