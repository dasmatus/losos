//! The box's features as one stateless MCP server, as rules without I/O:
//! the tools it lists, the JSON-RPC it speaks and the envelope every answer
//! comes in. The losos-mcp binary (`backend/src/bin/losos-mcp.rs`) brings
//! stdin and stdout, the token, the schema, curl and the box's files.
#![no_std]

// Where the writes end: the hand-made tools (tools.rs) write only LosOS
// Tag's objects. The rest come from the `agentTools` field (listed.rs), each
// with its own document, and the box checks every call against the person's
// grants.
//
// The MCP registry is a file beside tag.json that `mcp_install`, `mcp_list`
// and `mcp_remove` read and write themselves (local.rs), once the box has
// said who the token is; an AI tool's token needs the person's write grant
// for it.

extern crate alloc;

pub mod answer;
pub mod caller;
mod envelope;
mod graph;
mod listed;
mod local;
pub mod lososd;
pub mod registry;
mod request;
pub mod server;
pub mod tools;
mod trouble;
mod written;

#[cfg(test)]
mod tests;
