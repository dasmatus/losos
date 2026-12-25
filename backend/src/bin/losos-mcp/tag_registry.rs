//! The files the server's local tools work on: the MCP registry beside
//! `tag.json`, the store's records and the grants to AI tools.

use losos_ctl::agents::{GrantFile, Grants};
use losos_ctl::tag::mcps::{self, McpEntry, Transport};
use losos_mcp_core::caller::Caller;
use losos_mcp_core::registry::{NewServer, Registry};
use serde_json::{json, Value};

/// The registry `losos_ctl::tag::mcps` keeps. That module checks an entry
/// before it is written: no credentials, a command without a shell, and only
/// an endpoint on loopback, a private or a link-local address.
pub(crate) struct TagRegistry {
    grants: GrantFile,
}

impl TagRegistry {
    /// The box's registry, with the grants in `grants`.
    pub(crate) fn new(grants: GrantFile) -> Self {
        Self { grants }
    }
}

impl Registry for TagRegistry {
    type Transport = Transport;

    fn grants(&self, person: &str) -> Grants {
        self.grants.of(person)
    }

    fn transport(&self, given: Value) -> Result<Transport, String> {
        serde_json::from_value(given).map_err(|why| format!("an MCP transport: {why}"))
    }

    fn install(&self, caller: &Caller, server: &NewServer<Transport>) -> Result<(), String> {
        let entry = McpEntry::build()
            .slug(server.slug().to_string())
            .display(server.display().to_string())
            .transport(server.transport().clone())
            .enabled(server.is_enabled())
            .owner(server.owner().to_string())
            .granted(Vec::new())
            .done();
        mcps::install(caller.name(), caller.is_admin(), entry).map(drop)
    }

    fn kept(&self, slug: &str) -> Option<Value> {
        mcps::load().find(slug).map(|entry| json!(entry))
    }

    fn visible(&self, caller: &Caller) -> Value {
        json!(mcps::load().list(caller.name(), caller.is_admin()))
    }

    fn remove(&self, caller: &Caller, slug: &str) -> Result<(), String> {
        mcps::remove(caller.name(), caller.is_admin(), slug)
    }

    fn store_installed(&self) -> Value {
        mcps::store_installed()
    }
}
