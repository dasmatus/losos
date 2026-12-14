//! The checked-in MCP servers the store offers when the catalogues do not
//! answer. The rows carry the same ids as the live sources, so an install
//! made while upstream was down keeps working from this list.

use super::{id_for, StoreItem, StoreKind};

/// The checked-in MCP subset: shown when the catalogues do not answer, and
/// what a curated id resolves to afterwards. Every row is a package that
/// exists under that name, with the program it installs.
pub(super) const CURATED_MCPS: &[(&str, &str, &str, &str, &[&str])] = &[
    (
        "filesystem",
        "Read and write files in this add-on's own folder.",
        "npm:@modelcontextprotocol/server-filesystem",
        "files",
        &["mcp-server-filesystem", "/home/mcp"],
    ),
    (
        "memory",
        "A knowledge graph the assistant keeps between sessions.",
        "npm:@modelcontextprotocol/server-memory",
        "memory",
        &["mcp-server-memory"],
    ),
    (
        "sequential-thinking",
        "Work a problem out step by step, revising earlier steps.",
        "npm:@modelcontextprotocol/server-sequential-thinking",
        "reasoning",
        &["mcp-server-sequential-thinking"],
    ),
    (
        "fetch",
        "Turn a web page into text an assistant can read.",
        "pypi:mcp-server-fetch",
        "web",
        &["mcp-server-fetch"],
    ),
    (
        "git",
        "Read, search and change Git repositories in this add-on's folder.",
        "pypi:mcp-server-git",
        "development",
        &["mcp-server-git", "--repository", "/home/mcp"],
    ),
    (
        "sqlite",
        "Query and change a SQLite database in this add-on's folder.",
        "pypi:mcp-server-sqlite",
        "data",
        &["mcp-server-sqlite", "--db-path", "/home/mcp/data.sqlite"],
    ),
    (
        "time",
        "The time now in any zone, and conversions between zones.",
        "pypi:mcp-server-time",
        "productivity",
        &["mcp-server-time"],
    ),
];

pub(super) fn curated_mcps() -> Vec<StoreItem> {
    CURATED_MCPS
        .iter()
        .map(|(name, summary, install, category, _)| StoreItem {
            id: id_for("mcp:curated", name),
            kind: StoreKind::Mcp,
            name: (*name).into(),
            summary: (*summary).into(),
            source: "MCPHub".into(),
            publisher: "Model Context Protocol".into(),
            verified: Some(true),
            category: Some((*category).into()),
            install_ref: (*install).into(),
            icon_url: None,
        })
        .collect()
}
