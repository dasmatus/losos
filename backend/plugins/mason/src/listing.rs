//! `GET /api/mason/servers`: every language server Mason has, and which of
//! them this box keeps for the browser.

use crate::{Kept, Package, Server, Shelf};
use alloc::vec::Vec;
use losos_plugin::Response;
use losos_states::State;
use serde_json::{json, Value};

pub struct Listing;

impl Listing {
    #[must_use]
    pub fn answer() -> Response {
        let kept = Shelf::list();
        let registry = Shelf::registry();
        let packages = registry
            .as_ref()
            .map(|registry| registry.packages().as_slice());
        let packages = packages.unwrap_or_default();
        // Before a first download there is no list, only these.
        let known = |server: &Server| {
            packages
                .iter()
                .any(|package| package.name() == server.name())
        };
        let missing = Server::all().into_iter().filter(|server| !known(server));
        let mut servers: Vec<Value> = missing
            .map(|server| Self::row(server.name(), None, &kept))
            .collect();
        servers.extend(
            packages
                .iter()
                .map(|package| Self::row(package.name(), Some(package), &kept)),
        );
        Response::ok(&json!({
            "release": registry.as_ref().map(crate::Registry::release),
            "servers": servers,
        }))
    }

    fn row(name: &str, package: Option<&Package>, kept: &[Kept]) -> Value {
        let kept = kept.iter().find(|kept| kept.name() == name);
        json!({
            "name": name,
            "languages": package.map(Package::languages).cloned().unwrap_or_default(),
            "newest": package.map(Package::version),
            "browser": Server::read(name).is_some(),
            "state": kept.map(|kept| State::as_str(kept.state())),
            "version": kept.and_then(|kept| kept.version().as_ref()),
            "message": kept.and_then(|kept| kept.message().as_ref()),
        })
    }
}
