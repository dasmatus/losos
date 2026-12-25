//! The box's API as MCP tools for AI agents, one per lososd route: each
//! route of `sections.json` is in `agents.json`, as a tool or as `never`
//! with the reason. A tool is called as the GraphQL field with its name in
//! camelCase. `GET /api/agents/tools` lists the ones a caller may call, so
//! a client keeps no copy of its own.

pub mod catalogue;
pub mod grants;
pub mod input;
pub mod tool;

pub use catalogue::Catalogue;
pub use grants::{GrantFile, Grants, Refusal};
pub use tool::{Kind, Tool};

#[cfg(test)]
mod grant_tests;
#[cfg(test)]
mod graph_tests;
#[cfg(test)]
mod tests;
