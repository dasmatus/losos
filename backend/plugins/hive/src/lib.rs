//! The hive plugin behind Mesh and Storage: the paired boxes, their combined
//! storage, and pairing by a code (ten minutes, or the other box's). Plugins
//! reach no socket, so each call runs `losos-hivemind` or `losos-volumes`;
//! `edge.json` and `candidates` on /run are what the service and the edge's
//! heartbeat share.
#![no_std]

extern crate alloc;

use alloc::{string::String, vec::Vec};

mod ask;
mod storage;
mod typed;
mod view;

pub use ask::{Refused, Service};
pub use storage::Storage;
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
            ("GET", "/api/hive/storage") => Response::ok(&Storage::read()),
            ("POST", "/api/hive/code") => Self::code(),
            ("POST", "/api/hive/pair") => Self::pair(&req),
            _ => Response::error(404, "not found"),
        }
    }
}

losos_plugin::export!(HivePlugin);
