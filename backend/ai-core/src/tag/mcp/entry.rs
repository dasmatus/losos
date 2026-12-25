//! One registered MCP server, and what no entry may hold.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::super::grant::Grant;
use super::super::{PlainText, Slug};
use super::{Lookup, McpLimit, McpUrl};

/// One transport: a local command, or a local/self-hosted endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Transport {
    /// A local command, started with no environment and literal args.
    Stdio { command: String, args: Vec<String> },
    /// A local/self-hosted JSON-RPC endpoint ([`McpUrl`]).
    Http { url: String },
}

/// One registered MCP server. No secrets, by construction and by
/// [`McpEntry::checked`]: a server reads them from its own credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpEntry {
    /// The slug an assistant names and the tool namespace uses.
    pub slug: String,
    /// The name people see.
    pub display: String,
    /// How the box reaches it.
    pub transport: Transport,
    /// A disabled entry is never advertised or called.
    #[serde(default = "McpEntry::starts_enabled")]
    pub enabled: bool,
    /// Who registered it; `everyone` is the box's own.
    #[serde(default)]
    pub owner: String,
    /// Assistants that may call it without naming it in their own `mcps`:
    /// the one a store add-on was installed into, or `*` for an add-on
    /// installed on the whole box. Only store manifests set it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub granted: Vec<String>,
}

impl McpEntry {
    fn starts_enabled() -> bool {
        true
    }

    /// Whether this may be registered and called now: well formed, and an
    /// HTTP server's name resolves to local addresses alone.
    /// # Errors
    /// The reason, when the entry is refused.
    pub fn checked(&self, lookup: Lookup<'_>) -> Result<(), String> {
        self.well_formed()?;
        if let Transport::Http { url } = &self.transport {
            McpUrl::parse(url)?.pin(lookup)?;
        }
        Ok(())
    }

    /// Refuse what no entry may hold, asking the network nothing.
    /// # Errors
    /// The reason, when the entry is refused.
    pub fn well_formed(&self) -> Result<(), String> {
        Slug {
            name: &self.slug,
            what: "an MCP's slug",
        }
        .check()?;
        let most = usize::from(Self::most_granted());
        if self.granted.len() > most {
            return Err(format!("an MCP names at most {most} assistants"));
        }
        for assistant in &self.granted {
            if assistant != Grant::EveryAssistant.as_str() {
                Slug {
                    name: assistant,
                    what: "an assistant granted an MCP",
                }
                .check()?;
            }
        }
        let most = McpLimit::LabelChars.count();
        if self.display.trim().is_empty() || self.display.chars().count() > most {
            return Err(format!("an MCP shows one name, at most {most} characters"));
        }
        if self.owner.is_empty() || self.owner.chars().count() > most {
            return Err("an MCP has a maker".into());
        }
        match &self.transport {
            Transport::Stdio { command, args } => Self::command_checked(command, args),
            Transport::Http { url } => McpUrl::parse(url).map(|_| ()),
        }
    }

    /// An absolute path, or a bare name the store's own add-ons start: its
    /// MCPs are `socat - UNIX-CONNECT:<socket>`. A shell never is one.
    fn command_checked(command: &str, args: &[String]) -> Result<(), String> {
        let known = command.starts_with('/') || matches!(command, "socat" | "losos-mcp");
        if !known
            || command.chars().count() > McpLimit::CommandChars.count()
            || PlainText(command).has_control()
        {
            return Err("a local MCP is an absolute path or a known command".into());
        }
        let most = McpLimit::Args.count();
        if args.len() > most {
            return Err(format!("a local MCP takes at most {most} arguments"));
        }
        for arg in args {
            if arg.chars().count() > McpLimit::ArgChars.count() || PlainText(arg).has_control() {
                return Err("an MCP argument has no control characters".into());
            }
            if Self::is_secretish(arg) {
                return Err("an MCP entry carries no tokens or passwords".into());
            }
        }
        Ok(())
    }

    /// Whether an argument looks like a credential.
    fn is_secretish(arg: &str) -> bool {
        let lower = arg.to_ascii_lowercase();
        [
            "token=",
            "password=",
            "passwd=",
            "secret=",
            "api_key=",
            "apikey=",
            "--token",
            "--password",
            "--api-key",
            "bearer ",
            "private_key=",
        ]
        .iter()
        .any(|needle| lower.contains(needle))
            || lower.contains('@') && lower.contains("://")
    }

    /// Whether `who` may change or remove this entry.
    #[must_use]
    pub fn editable_by(&self, who: &str, admin: bool) -> bool {
        admin || self.owner == who
    }
}

#[cfg(test)]
mod tests;
