//! The mail plugin: a person's own folders and their filters in LosOS
//! Mail, beside lososd's `/api/mail` (backend/src/mail.rs), which reads and
//! sends the mail itself.
//!
//! Every call is made to Stalwart as the person LosOS Login signed in,
//! through its administrator, as lososd's own mail calls are:
//! `<name>@<domain>%losos` with the secret `modules/mail.nix` made. The
//! manifest grants that one loopback origin and that one file, and both
//! exist only while mail is live on this box; otherwise every route
//! answers 404, as lososd's do.
//! What the routes do is [`model`]; what a filter is, and the Sieve it
//! becomes, is [`sieve`].
#![no_std]

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};

pub mod base64;
pub mod model;
pub mod sieve;

use losos_plugin::{Lock, Plugin, Request, Response};
use model::{refuse, Refused, Server};
use serde_json::{json, Value};

mod live;
use live::Live;

/// lososd's own name for the server's administrator (backend/mail-core/src/login.rs).
const MASTER_USER: &str = "losos";
/// The group LosOS Login holds an unfinished account in.
const LOCKED: &str = "losos-locked";
const USING: [&str; 3] = [
    "urn:ietf:params:jmap:core",
    "urn:ietf:params:jmap:mail",
    "urn:ietf:params:jmap:sieve",
];
/// The largest answer read: a folder list, or a script of a hundred
/// filters.
const MAX_ANSWER: u64 = 8 * 1024 * 1024;
/// How long a person's account id is remembered.
const ACCOUNT_SECS: u32 = 3600;

fn not_up() -> Refused {
    Refused::build()
        .status(503)
        .message("the mail server is starting; try again in a minute".into())
        .code(None)
        .detail(None)
        .done()
}

fn answer(r: Result<Value, Refused>) -> Response {
    match r {
        Ok(v) => Response::ok(&v),
        Err(e) => {
            if let Some(d) = e.detail() {
                losos_plugin::Log::warn(d);
            }
            Response::json(
                e.status(),
                &json!({ "error": e.message(), "code": e.code() }),
            )
        }
    }
}

/// The folder a route names, checked before it reaches a request.
fn folder_id(req: &Request) -> Result<String, Refused> {
    match req.param("id") {
        Some(id) if sieve::is_id(id) => Ok(id.to_string()),
        _ => refuse(404, "there is no such folder"),
    }
}

/// Anything that changes the script or empties a folder, one at a time.
fn locked(work: impl FnOnce() -> Result<Value, Refused>) -> Result<Value, Refused> {
    let _guard = Lock::acquire("mail")
        .map_err(|e| not_up().with_detail(Some(format!("the mail lock: {e}"))))?;
    work()
}

pub struct MailPlugin;

impl Plugin for MailPlugin {
    fn handle(req: Request) -> Response {
        let doc = req.json_value();
        answer(Live::open(&req).and_then(|mut live| {
            let server: &mut dyn Server = &mut live;
            match (req.method.as_str(), req.route.as_str()) {
                ("POST", "/api/mail/folders") => model::create_folder(server, &doc),
                ("PUT", "/api/mail/folders/{id}") => {
                    let id = folder_id(&req)?;
                    model::update_folder(server, &id, &doc)
                }
                ("DELETE", "/api/mail/folders/{id}") => {
                    let id = folder_id(&req)?;
                    locked(|| model::delete_folder(server, &id))
                }
                ("GET", "/api/mail/filters") => model::get_filters(server),
                ("PUT", "/api/mail/filters") => locked(|| model::put_filters(server, &doc)),
                _ => refuse(404, "not found"),
            }
        }))
    }
}

losos_plugin::export!(MailPlugin);
