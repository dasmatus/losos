//! The box's API as MCP tools for AI agents (`losos-agents-core`), and the
//! file each person's grants to their AI tools are kept in.
//! `GET /api/agents/tools` lists the tools a caller may call, so a client
//! keeps no copy of its own.

mod grant_file;
#[cfg(test)]
mod grant_file_tests;
#[cfg(test)]
mod graph_tests;

pub use grant_file::GrantFile;
pub use losos_agents_core::*;
