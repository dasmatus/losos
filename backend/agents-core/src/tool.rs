//! One tool: a route, what it does, and what calling it changes.

use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;
use serde_json::{json, Value};

use super::input::{Documented, Input};
use super::operation::Operation;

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
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(route, does, body))]
pub struct Entry {
    route: String,
    kind: Kind,
    does: String,
    #[serde(default)]
    secure: bool,
    #[serde(default)]
    body: Option<String>,
}

/// A tool: its name and its entry, the route split into method and path.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, with(operation), build)]
pub struct Tool {
    name: String,
    method: String,
    path: String,
    entry: Entry,
    /// The body as `schema.json` documents it, if it does.
    documented: Option<Documented>,
    /// The GraphQL field it is called as; none in [`Catalogue::bare`].
    ///
    /// [`Catalogue::bare`]: super::Catalogue::bare
    operation: Option<Operation>,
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

    /// The field of the GraphQL API the tool called `name` is: the name in
    /// camelCase, `mailSend` for `mail_send`.
    #[must_use]
    pub fn field(name: &str) -> String {
        let mut field = String::new();
        for (at, word) in name.split('_').enumerate() {
            let (first, rest) = word.split_at(word.len().min(1));
            if at == 0 {
                field.push_str(first);
            } else {
                field.push_str(&first.to_ascii_uppercase());
            }
            field.push_str(rest);
        }
        field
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

    /// The tool as MCP's `tools/list` carries it, with its GraphQL document
    /// in `_meta`: the arguments but `confirm` are the document's variables.
    #[must_use]
    pub fn listing(&self) -> Value {
        let kind = self.kind();
        let document = self.operation.as_ref().map(Operation::document);
        json!({
            "name": self.name,
            "description": self.description(),
            "inputSchema": Input::of(self),
            "annotations": {
                "readOnlyHint": kind == Kind::Read,
                "destructiveHint": kind == Kind::Destructive,
                "idempotentHint": matches!(self.method.as_str(), "GET" | "PUT"),
                "openWorldHint": false,
            },
            "_meta": {
                "losos/document": document,
                "losos/kind": kind.word(),
                "losos/secure": self.secure(),
            },
        })
    }
}
