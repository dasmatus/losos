//! The box's GraphQL API over curl, as the token's person.

use std::io::Write;
use std::process::{Command, Stdio};

use losos_ctl::agents::Operation;
use losos_ctl::graph_text::GraphText;
use losos_graph::Operations;
use losos_mcp_core::answer::Printed;
use losos_mcp_core::lososd::{HttpCall, Lososd};

/// The token and the schema: every call is a curl of its own.
pub(crate) struct Curl {
    /// Where the box answers, as `http://<host>:<port>`.
    address: String,
    token: String,
    operations: Operations,
}

impl Curl {
    /// This box as `token`'s person.
    pub(crate) fn with_token(token: &str) -> Self {
        Self::at("http://127.0.0.1:8082", token)
    }

    /// The box at `address` as `token`'s person.
    pub(crate) fn at(address: &str, token: &str) -> Self {
        Self {
            address: address.to_string(),
            token: token.trim().to_string(),
            operations: GraphText::operations(),
        }
    }

    /// The program and its arguments, the body left for standard input.
    fn command(&self, call: &HttpCall) -> Command {
        let mut curl = Command::new("curl");
        curl.args(["-sS", "-w", "\n%{http_code}"])
            .args(["--max-time", &call.limit().as_secs().to_string()])
            .args(["-H", &format!("Authorization: Bearer {}", self.token)])
            .arg(format!("{}/api/graphql", self.address))
            .args(["-H", "Content-Type: application/json"])
            .args(["--data-binary", "@-"]);
        if let Some(name) = call.confirm() {
            curl.args(["-H", &format!("X-Losos-Confirm: {name}")]);
        }
        curl
    }

    fn run(&self, call: &HttpCall) -> std::io::Result<Printed> {
        let mut running = self
            .command(call)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut input) = running.stdin.take() {
            // A curl that has already given up says why on its own.
            let _ = input.write_all(call.body().as_bytes());
        }
        let out = running.wait_with_output()?;
        Ok(Printed::new(out.status.code(), out.stdout, out.stderr))
    }
}

impl Lososd for Curl {
    fn has_token(&self) -> bool {
        !self.token.is_empty()
    }

    fn operation(&self, name: &str) -> Option<Operation> {
        let found = self.operations.get(name)?;
        Some(Operation::new(
            found.reads(),
            found.document().clone(),
            found.arguments().clone(),
        ))
    }

    fn send(&self, call: &HttpCall) -> Result<Printed, String> {
        self.run(call).map_err(|why| why.to_string())
    }
}
