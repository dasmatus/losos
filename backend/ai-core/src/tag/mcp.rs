//! The MCP servers this box trusts, and the JSON-RPC said to them. The
//! registry is an allowlist: only an entry that passes its checks is ever
//! called, and only for an assistant it is granted to. No secret lives in
//! it, and no server outside the box's own network is accepted.

mod address;
mod entry;
mod installed;
mod limit;
mod manifest;
mod registry;
mod rpc;
mod session;
mod tools;
mod url;

pub use address::{HostName, Resolved};
pub use entry::{McpEntry, Transport};
pub use installed::Installed;
pub use limit::McpLimit;
pub use manifest::StoreManifest;
pub use registry::Registry;
pub use rpc::Rpc;
pub use session::SessionId;
pub use tools::{ToolAnswer, ToolAsk, ToolList};
pub use url::{Lookup, McpUrl};
