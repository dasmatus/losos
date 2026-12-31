//! The checked-in MCP servers the store offers when the catalogues do not
//! answer. They carry the live sources' ids, so an install made while
//! upstream was down keeps working; each names a package that exists.

use alloc::{string::String, vec::Vec};

use crate::{StoreItem, StoreKind};

/// One checked-in MCP server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CuratedMcp {
    Filesystem,
    Memory,
    SequentialThinking,
    Fetch,
    Git,
    Sqlite,
    Time,
}

impl CuratedMcp {
    #[must_use]
    pub fn every() -> [Self; 7] {
        [
            Self::Filesystem,
            Self::Memory,
            Self::SequentialThinking,
            Self::Fetch,
            Self::Git,
            Self::Sqlite,
            Self::Time,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Filesystem => "filesystem",
            Self::Memory => "memory",
            Self::SequentialThinking => "sequential-thinking",
            Self::Fetch => "fetch",
            Self::Git => "git",
            Self::Sqlite => "sqlite",
            Self::Time => "time",
        }
    }

    fn summary(self) -> &'static str {
        match self {
            Self::Filesystem => "Read and write files in this add-on's own folder.",
            Self::Memory => "A knowledge graph the assistant keeps between sessions.",
            Self::SequentialThinking => "Work a problem out step by step, revising earlier steps.",
            Self::Fetch => "Turn a web page into text an assistant can read.",
            Self::Git => "Read, search and change Git repositories in this add-on's folder.",
            Self::Sqlite => "Query and change a SQLite database in this add-on's folder.",
            Self::Time => "The time now in any zone, and conversions between zones.",
        }
    }

    fn install(self) -> &'static str {
        match self {
            Self::Filesystem => "npm:@modelcontextprotocol/server-filesystem",
            Self::Memory => "npm:@modelcontextprotocol/server-memory",
            Self::SequentialThinking => "npm:@modelcontextprotocol/server-sequential-thinking",
            Self::Fetch => "pypi:mcp-server-fetch",
            Self::Git => "pypi:mcp-server-git",
            Self::Sqlite => "pypi:mcp-server-sqlite",
            Self::Time => "pypi:mcp-server-time",
        }
    }

    fn category(self) -> &'static str {
        match self {
            Self::Filesystem => "files",
            Self::Memory => "memory",
            Self::SequentialThinking => "reasoning",
            Self::Fetch => "web",
            Self::Git => "development",
            Self::Sqlite => "data",
            Self::Time => "productivity",
        }
    }

    /// The program the package installs, with its arguments.
    #[must_use]
    pub fn command(self) -> &'static [&'static str] {
        match self {
            Self::Filesystem => &["mcp-server-filesystem", "/home/mcp"],
            Self::Memory => &["mcp-server-memory"],
            Self::SequentialThinking => &["mcp-server-sequential-thinking"],
            Self::Fetch => &["mcp-server-fetch"],
            Self::Git => &["mcp-server-git", "--repository", "/home/mcp"],
            Self::Sqlite => &["mcp-server-sqlite", "--db-path", "/home/mcp/data.sqlite"],
            Self::Time => &["mcp-server-time"],
        }
    }

    fn id(self) -> String {
        StoreItem::id_for("mcp:curated", self.name())
    }

    /// The curated server an item is, by its id or its install reference.
    #[must_use]
    pub fn matching(item_id: &str, install: &str) -> Option<Self> {
        Self::every()
            .into_iter()
            .find(|server| server.id() == item_id || server.install() == install)
    }

    fn item(self) -> StoreItem {
        StoreItem::build()
            .id(self.id())
            .kind(StoreKind::Mcp)
            .name(self.name().into())
            .summary(self.summary().into())
            .source("LosOS".into())
            .publisher("Model Context Protocol".into())
            .author(None)
            .author_url(None)
            .verified(Some(true))
            .category(Some(self.category().into()))
            .install_ref(self.install().into())
            .icon_url(None)
            .done()
    }

    /// Every curated server as a store entry.
    #[must_use]
    pub fn items() -> Vec<StoreItem> {
        Self::every().into_iter().map(Self::item).collect()
    }
}
