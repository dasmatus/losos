//! What the box keeps in files of its own: the MCP servers its assistants
//! may call, what its store installed, and what people let their AI tools do.

use alloc::string::String;

use losos_agents_core::Grants;
use serde_json::Value;

use crate::caller::Caller;

/// The MCP server `mcp_install` was asked to register.
#[derive(Debug, Clone, PartialEq)]
pub struct NewServer<Transport> {
    slug: String,
    display: String,
    transport: Transport,
    enabled: bool,
    owner: String,
}

impl<Transport> NewServer<Transport> {
    /// An enabled server of `owner`'s.
    pub(crate) fn new(slug: &str, display: &str, transport: Transport, owner: &str) -> Self {
        Self {
            slug: slug.into(),
            display: display.into(),
            transport,
            enabled: true,
            owner: owner.into(),
        }
    }

    /// The same server, `enabled` or not.
    pub(crate) fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    /// The name an assistant calls it by.
    #[must_use]
    pub fn slug(&self) -> &str {
        &self.slug
    }

    /// The name people see.
    #[must_use]
    pub fn display(&self) -> &str {
        &self.display
    }

    /// How the box reaches it.
    #[must_use]
    pub fn transport(&self) -> &Transport {
        &self.transport
    }

    /// Whether an assistant may call it yet.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Whose it is.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }
}

/// The files this server reads and writes itself. Who may change which
/// entry, and what an entry may hold, are the registry's own rules.
pub trait Registry {
    /// How the box reaches a server.
    type Transport;

    /// What `person` lets their AI tools do.
    fn grants(&self, person: &str) -> Grants;

    /// Reads a transport as the agent wrote it.
    /// # Errors
    /// What is wrong with its shape.
    fn transport(&self, given: Value) -> Result<Self::Transport, String>;

    /// Registers a server, or replaces one the caller may change.
    /// # Errors
    /// Why it was refused.
    fn install(&self, caller: &Caller, server: &NewServer<Self::Transport>) -> Result<(), String>;

    /// The entry of that name as the file holds it now.
    fn kept(&self, slug: &str) -> Option<Value>;

    /// The entries this caller may see.
    fn visible(&self, caller: &Caller) -> Value;

    /// Removes an entry.
    /// # Errors
    /// Why it was refused.
    fn remove(&self, caller: &Caller, slug: &str) -> Result<(), String>;

    /// What the store installed, without settings that may hold secrets.
    fn store_installed(&self) -> Value;
}
