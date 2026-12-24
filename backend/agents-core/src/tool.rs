//! One tool: a route, what it does, and what calling it changes.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;
use serde_json::{json, Value};

/// What calling a tool changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Nothing: it only looks.
    Read,
    /// Something the person can see and undo.
    Write,
    /// It deletes, pays, sends something off the box or changes the whole
    /// box; each call is confirmed by the tool's own name.
    Destructive,
}

impl Kind {
    /// The word `agents.json` and the listing use.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Kind::Read => "read",
            Kind::Write => "write",
            Kind::Destructive => "destructive",
        }
    }
}

/// One entry of `agents.json`'s `tools`, before its name is joined in.
#[derive(Debug, Clone, Deserialize)]
pub struct Entry {
    pub route: String,
    pub kind: Kind,
    pub does: String,
    #[serde(default)]
    pub secure: bool,
    #[serde(default)]
    pub query: BTreeMap<String, String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub raw: bool,
}

/// A tool: its name and its entry, the route split into method and path.
#[derive(Debug, Clone)]
pub struct Tool {
    pub name: String,
    pub method: String,
    pub path: String,
    pub entry: Entry,
    /// The body as `schema.json` documents it, a JSON schema, if it does.
    pub documented: Option<Value>,
}

impl Tool {
    /// `METHOD /path`, as `sections.json` keys it.
    #[must_use]
    pub fn route(&self) -> &str {
        &self.entry.route
    }

    /// What calling it changes.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.entry.kind
    }

    /// Whether it reaches super duper secure messaging.
    #[must_use]
    pub fn secure(&self) -> bool {
        self.entry.secure
    }

    /// The `{name}`s of its path, in order.
    #[must_use]
    pub fn path_params(&self) -> Vec<&str> {
        self.path
            .split('/')
            .filter_map(|segment| segment.strip_prefix('{')?.strip_suffix('}'))
            .collect()
    }

    /// The description an agent reads: what it does, and the care it asks.
    #[must_use]
    pub fn description(&self) -> String {
        let mut text = self.entry.does.clone();
        if self.kind() == Kind::Destructive {
            text.push_str(
                " This cannot be undone from here: ask the person first, then pass \
                 confirm with this tool's name.",
            );
        }
        if self.secure() {
            text.push_str(
                " Super duper secure messaging: answers only for a person who opened \
                 it to AI tools.",
            );
        }
        text
    }

    /// The tool as MCP's `tools/list` carries it, with the route in `_meta`
    /// so a client can make the call without a table of its own.
    #[must_use]
    pub fn listing(&self) -> Value {
        let kind = self.kind();
        json!({
            "name": self.name,
            "description": self.description(),
            "inputSchema": crate::input::Input::of(self),
            "annotations": {
                "readOnlyHint": kind == Kind::Read,
                "destructiveHint": kind == Kind::Destructive,
                "idempotentHint": matches!(self.method.as_str(), "GET" | "PUT"),
                "openWorldHint": false,
            },
            "_meta": {
                "losos/method": self.method,
                "losos/path": self.path,
                "losos/kind": kind.word(),
                "losos/secure": self.secure(),
                "losos/query": self.entry.query.keys().collect::<Vec<_>>(),
                "losos/rawBody": self.entry.raw,
            },
        })
    }
}
