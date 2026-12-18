//! The hive plugin behind Settings › Mesh's Hive section: `GET /api/hive`
//! (`{ on, standby, key, peers }`), `POST /api/hive/code` (a code shown here
//! for ten minutes) and `POST /api/hive/pair` (`{ address, code }`). Plugins
//! reach no socket, so each call runs `losos-hivemind ask`; `edge.json` and
//! `candidates` on /run are what the service and the edge's heartbeat share.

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
