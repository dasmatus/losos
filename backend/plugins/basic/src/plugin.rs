//! The plugin as lososd loads it: the routes over the real host.

use losos_plugin::{Plugin, Request, Response};

use crate::handle_with;
use crate::host::Real;

pub struct Basic;

impl Plugin for Basic {
    fn handle(req: Request) -> Response {
        let mut host = Real {
            caller: req.caller.clone(),
        };
        handle_with(&mut host, &req, losos_plugin::Clock::now())
    }
}
