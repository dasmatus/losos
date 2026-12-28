//! `losos-mcp`: the box's own features, as one stateless MCP server on
//! stdin and stdout. What it answers is losos-mcp-core's; this program
//! brings the lines, the token (`LOSOS_MCP_TOKEN`), the box's GraphQL
//! schema, curl to its loopback, the MCP registry's file and the grants.

use std::io::{BufRead, Write};

use losos_ctl::agents::GrantFile;
use losos_mcp_core::registry::Registry;
use losos_mcp_core::server::Server;

#[path = "losos-mcp/curl.rs"]
mod curl;
#[path = "losos-mcp/tag_registry.rs"]
mod tag_registry;

use curl::Curl;
use tag_registry::TagRegistry;

/// The one loop, until stdin ends: a line in, at most one line out.
struct Lines<'env, Kept>(Server<'env, Kept>);

impl<Kept: Registry> Lines<'_, Kept> {
    fn serve(&self, input: impl BufRead, output: &mut dyn Write) {
        for line in input.lines() {
            let Ok(line) = line else { return };
            if let Some(answer) = self.0.answer(&line) {
                // A client that is gone hears nothing more.
                let _ = writeln!(output, "{answer}");
            }
        }
    }
}

fn main() {
    let token = std::env::var("LOSOS_MCP_TOKEN").unwrap_or_default();
    let lososd = Curl::with_token(&token);
    let files = TagRegistry::new(GrantFile::from_env());
    let server = Server::new(&lososd, &files, losos_ctl::version::VERSION);
    Lines(server).serve(std::io::stdin().lock(), &mut std::io::stdout());
}

#[cfg(test)]
#[path = "losos-mcp/fake_box.rs"]
mod fake_box;
#[cfg(test)]
#[path = "losos-mcp/http_tests.rs"]
mod http_tests;
#[cfg(test)]
#[path = "losos-mcp/tests.rs"]
mod tests;
