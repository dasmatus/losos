//! The box's API as MCP tools for AI agents, one per lososd route. Every
//! route `backend/sections.json` lists is sorted in `backend/agents.json`,
//! as a tool or as `never` with the reason, and the tests here fail on one
//! that is not. `GET /api/agents/tools` lists the tools a caller may call,
//! so a client keeps no copy of its own.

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
mod tests;
