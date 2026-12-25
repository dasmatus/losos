//! The box's API as MCP tools for AI agents, one per lososd route. Every
//! route `backend/sections.json` lists is sorted in `backend/agents.json`,
//! as a tool or as `never` with the reason; the tests fail on one that is
//! not. lososd serves the list and keeps the file of grants.
#![no_std]

extern crate alloc;

pub mod catalogue;
pub mod grant_book;
pub mod grants;
pub mod input;
pub mod operation;
pub mod patience;
pub mod tool;

pub use catalogue::Catalogue;
pub use grant_book::GrantBook;
pub use grants::{Grants, Refusal};
pub use operation::Operation;
pub use tool::{Kind, Tool};

#[cfg(test)]
mod grant_tests;
#[cfg(test)]
mod tests;
