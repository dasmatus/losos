//! The hive plugin: Settings › Mesh's Hive section. hivemind
//! (`modules/hivemind.nix`) keeps people's files ready on paired boxes;
//! this plugin lists those boxes and pairs another.
//!
//! - `GET /api/hive`: `{ on, standby, key, peers: [{name, url, key, moved}] }`
//! - `POST /api/hive/code`: `{ code }`, shown on this box for ten minutes
//! - `POST /api/hive/pair` `{ address, code }`: `{ name }` of the box paired
//!
//! The control socket is root's alone and plugins reach no socket, so each
//! call runs `losos-hivemind ask`. `edge.json` and `candidates` are the
//! files the service and the edge's heartbeat share on /run.

mod ask;
mod typed;
mod view;

pub use ask::{Refused, Service};
pub use typed::Typed;
pub use view::View;

use losos_plugin::{Plugin, Request, Response};

pub struct HivePlugin;

impl HivePlugin {
    fn pair(req: &Request) -> Response {
        let Some(typed) = Typed::from_body(&req.json_value()) else {
            return Response::error(400, "an address and a 20-character code are needed");
        };
        match Service::ask(&["pair-type", &typed.url, &typed.code]) {
            Ok(words) => Response::ok(&serde_json::json!({ "name": words.first() })),
            Err(why) => Response::error(why.status(), why.message()),
        }
    }

    fn code() -> Response {
        match Service::ask(&["pair-show"]) {
            Ok(words) => Response::ok(&serde_json::json!({ "code": words.first() })),
            Err(why) => Response::error(why.status(), why.message()),
        }
    }
}

impl Plugin for HivePlugin {
    fn handle(req: Request) -> Response {
        match (req.method.as_str(), req.route.as_str()) {
            ("GET", "/api/hive") => Response::ok(&View::read().json()),
            ("POST", "/api/hive/code") => Self::code(),
            ("POST", "/api/hive/pair") => Self::pair(&req),
            _ => Response::error(404, "not found"),
        }
    }
}

losos_plugin::export!(HivePlugin);
