//! `losos-mcp`: the box's own features, as one stateless MCP server.
//! JSON-RPC 2.0 over stdin and stdout, MCP 2024-11-05, one object a line:
//! `initialize`, `tools/list` and `tools/call`. No state is kept here.
//!
//! Every call is one request to lososd's GraphQL API on loopback, as the
//! person of the token in `LOSOS_MCP_TOKEN`. Only the logs come from their
//! own service, `losos-logs`.
//!
//! # Validation, on every call
//!
//! A model checking its own work needs the document as the box now carries
//! it, so every tool's answer is an envelope rather than a bare body:
//!
//! ```json
//! { "answer": { … what the field answered … },
//!   "validation": { "tool", "route", "options", "status",
//!                   "document", "digest", "matched" } }
//! ```
//!
//! `route` is the GraphQL field that was asked, or the path or file of a
//! tool that has none. `status` is `read`, `written` (a second request
//! confirms the effect) or `failed` (with `error`, no document; the MCP
//! answer then has `isError`). A
//! hand-made write's `document` is the slice of `tagView` with the object
//! it named, `digest` the SHA-256 of that document, and `matched` whether
//! the box agrees with the write's own `options`.
//!
//! # Where the writes end
//!
//! The hand-made tools (`tools.rs`) write only LosOS Tag's objects. The
//! rest come from the `agentTools` field (`catalogue.rs`), each with its
//! own document, and the box checks every call against the person's grants.
//!
//! The MCP registry is a file beside `tag.json` that `mcp_install`,
//! `mcp_list` and `mcp_remove` read and write themselves (`local.rs`), once
//! the box has said who the token is; an AI tool's token needs the person's
//! write grant for it. Every entry kept is validated: no credentials, a
//! command without a shell, and only an endpoint on loopback, a private or a
//! link-local address. A public one is refused.

#[path = "losos-mcp/catalogue.rs"]
mod catalogue;
#[path = "losos-mcp/envelope.rs"]
mod envelope;
#[path = "losos-mcp/graph.rs"]
mod graph;
#[path = "losos-mcp/local.rs"]
mod local;
#[path = "losos-mcp/request.rs"]
mod request;
#[path = "losos-mcp/server.rs"]
mod server;
#[path = "losos-mcp/tools.rs"]
mod tools;
#[path = "losos-mcp/trouble.rs"]
mod trouble;
#[path = "losos-mcp/verify.rs"]
mod verify;

fn main() {
    let token = std::env::var("LOSOS_MCP_TOKEN").unwrap_or_default();
    let stdin = std::io::stdin();
    server::Server::new(graph::Graph::with(&token)).serve(stdin.lock(), &mut std::io::stdout());
}

#[cfg(test)]
#[path = "losos-mcp/catalogue_tests.rs"]
mod catalogue_tests;
#[cfg(test)]
#[path = "losos-mcp/fake_box.rs"]
mod fake_box;
#[cfg(test)]
#[path = "losos-mcp/graph_tests.rs"]
mod graph_tests;
#[cfg(test)]
#[path = "losos-mcp/http_tests.rs"]
mod http_tests;
#[cfg(test)]
#[path = "losos-mcp/local_tests.rs"]
mod local_tests;
#[cfg(test)]
#[path = "losos-mcp/tests.rs"]
mod tests;
