//! The tools this server names itself, beside the ones the box lists.

use alloc::vec;
use alloc::vec::Vec;

use serde_json::{json, Value};

/// One tool: what callers name, what answers it, and what the tool list
/// says of it.
#[derive(Debug, Clone)]
pub struct Tool {
    name: &'static str,
    reach: Reach,
    description: &'static str,
    /// The arguments' shape, as the tool list answers it.
    schema: Value,
    kind: Kind,
    /// For a write: the arguments that name its object in LosOS Tag.
    verify: &'static [&'static str],
}

/// What answers a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// A field of the box's GraphQL API.
    Field(&'static str),
    /// This server: a file on the box, or its own view of a field.
    Local(&'static str),
}

impl Reach {
    /// The field or path, as a call's `validation.route` carries it.
    #[must_use]
    pub fn route(self) -> &'static str {
        match self {
            Reach::Field(route) | Reach::Local(route) => route,
        }
    }
}

/// Which validation the call's envelope carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Read,
    /// A write whose effect the box is asked for again.
    Write,
    /// A write that cannot be undone, confirmed by the tool's own name.
    Destructive,
}

impl Tool {
    /// Every one of them.
    #[must_use]
    pub fn all() -> Vec<Tool> {
        [Tool::reads(), Tool::writes(), Tool::local()]
            .into_iter()
            .flatten()
            .collect()
    }

    /// What callers name.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// What answers it.
    #[must_use]
    pub fn reach(&self) -> Reach {
        self.reach
    }

    /// The arguments' shape, a JSON schema.
    #[must_use]
    pub fn schema(&self) -> &Value {
        &self.schema
    }

    /// What calling it changes.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The arguments that name a write's object in LosOS Tag.
    #[must_use]
    pub fn verify(&self) -> &'static [&'static str] {
        self.verify
    }

    /// It as the tool list answers it.
    pub(crate) fn listing(&self) -> Value {
        json!({
            "name": self.name, "description": self.description,
            "inputSchema": self.schema,
        })
    }

    /// What only looks.
    fn reads() -> Vec<Tool> {
        vec![
            Tool { name: "box_status", reach: Reach::Field("boxStatus"), description: "How this box is going, one page: state, sharing, the mesh, health, and validation with a digest of what the box answered.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
            Tool { name: "me", reach: Reach::Field("whoami"), description: "Who this token is on the box, and the sections it may read.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
            Tool { name: "cloud_search", reach: Reach::Field("search"), description: "Search everything the person may read on this box: files in LosOS Cloud, LosOS Repos code on default branches, their mail, the rooms of chat graded by the box's visibilities, so a hit above the caller's clearance never comes back.", schema: json!({ "type": "object", "properties": { "q": { "type": "string", "maxLength": 128 } }, "required": ["q"] }), kind: Kind::Read, verify: &[] },
            Tool { name: "cloud_files", reach: Reach::Field("cloudListFolder"), description: "Files and folders in the signed-in person's LosOS Cloud, by name.", schema: json!({ "type": "object", "properties": { "q": { "type": "string", "maxLength": 128 } } }), kind: Kind::Read, verify: &[] },
            Tool { name: "repos_list", reach: Reach::Field("reposList"), description: "LosOS Repos repositories, with the visibility and branch of each.", schema: json!({ "type": "object", "properties": { "q": { "type": "string", "maxLength": 128 } } }), kind: Kind::Read, verify: &[] },
            Tool { name: "repos_search", reach: Reach::Field("reposSearchCode"), description: "Lines matched on the default branch of every repository; graded like cloud_search.", schema: json!({ "type": "object", "properties": { "q": { "type": "string", "maxLength": 128 } }, "required": ["q"] }), kind: Kind::Read, verify: &[] },
            Tool { name: "mail_mailboxes", reach: Reach::Field("mailListFolders"), description: "The signed-in person's folders in LosOS Mail.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
            Tool { name: "mail_search", reach: Reach::Field("mailSearch"), description: "Search one mailbox (its id from mail_mailboxes) by subject and sender; the unread stays unread for the asker's own read.", schema: json!({ "type": "object", "properties": { "mailbox": { "type": "string", "maxLength": 128 }, "q": { "type": "string", "maxLength": 128 } }, "required": ["mailbox"] }), kind: Kind::Read, verify: &[] },
            Tool { name: "tag_view", reach: Reach::Field("tagView"), description: "LosOS Tag: the three visibilities, areas, bots and skills, the asks on the queue, and the past conversations.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
            Tool { name: "statistics", reach: Reach::Field("statistics"), description: "Traffic counts per app (Traefik's meter, one minute ring).", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
            Tool { name: "apps_list", reach: Reach::Field("appsList"), description: "The catalogue as this box carries it, and what is installed.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
            Tool { name: "problems_list", reach: Reach::Field("problemsList"), description: "What the box noticed going wrong, newest first. Read-only: a problem is the operator's to read.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
        ]
    }

    /// Whether the box refuses it to every AI tool, whatever its person
    /// granted: a clearance is what the person holds their AI tools to.
    #[must_use]
    pub fn never_for_agents(&self) -> bool {
        self.name == "tag_clearance"
    }

    /// What writes LosOS Tag's own objects.
    fn writes() -> Vec<Tool> {
        vec![
            Tool { name: "tag_ask", reach: Reach::Field("tagAsk"), description: "Ask LosOS Tag one question in the background: unified search grounds the answer on the box, the ask runs at the assistant's own clearance. The validation carries the ask's own id and its queue state.", schema: json!({ "type": "object", "properties": { "question": { "type": "string", "maxLength": 2000 }, "assistant": { "type": "string", "maxLength": 64 }, "room": { "type": "string", "maxLength": 255 }, "skills": { "type": "array", "items": { "type": "string" }, "maxItems": 8 } }, "required": ["question"] }), kind: Kind::Write, verify: &["id"] },
            Tool { name: "tag_assistant", reach: Reach::Field("tagAssistant"), description: "Add or replace one bot (name, colour, mascot, visibility). A person shapes their own; the box's own only an administrator. The validation carries the bot as the box now carries it.", schema: json!({ "type": "object", "properties": { "slug": { "type": "string", "maxLength": 48 }, "display": { "type": "string", "maxLength": 64 }, "prompt": { "type": "string", "maxLength": 2000 }, "clearance": { "type": "string", "enum": ["private", "internal", "public"] }, "color": { "type": "string", "maxLength": 16 }, "icon": { "type": "string", "maxLength": 16 }, "enabled": { "type": "boolean" } }, "required": ["slug", "display", "clearance"] }), kind: Kind::Write, verify: &["slug"] },
            Tool { name: "tag_skill", reach: Reach::Field("tagSkill"), description: "Add or replace one skill: instructions an ask carries. The seeded LosOS ones are read-only but for an administrator. The validation carries the skill as the box now carries it.", schema: json!({ "type": "object", "properties": { "slug": { "type": "string", "maxLength": 48 }, "display": { "type": "string", "maxLength": 64 }, "prompt": { "type": "string", "maxLength": 2000 } }, "required": ["slug", "display", "prompt"] }), kind: Kind::Write, verify: &["slug"] },
            Tool { name: "tag_clearance", reach: Reach::Field("tagClearanceSet"), description: "Set the person's own clearance to one of Git's three visibilities: what their companion and their own asks read at. The validation carries the clearance as the box now carries it.", schema: json!({ "type": "object", "properties": { "level": { "type": "string", "enum": ["private", "internal", "public"] } }, "required": ["level"] }), kind: Kind::Write, verify: &["level"] },
        ]
    }

    /// What this server answers itself.
    fn local() -> Vec<Tool> {
        vec![
            // The registry lives beside tag.json and is the only local file
            // these tools write.
            Tool { name: "mcp_install", reach: Reach::Local("/var/lib/losos/tag/mcps.json"), description: "Register one MCP server for this box's assistants, or replace one you made: a local command with literal arguments or a remote JSON-RPC endpoint. No secret belongs in the entry. The validation reads the entry back from the registry.", schema: json!({ "type": "object", "properties": { "slug": { "type": "string", "maxLength": 48 }, "display": { "type": "string", "maxLength": 64 }, "enabled": { "type": "boolean" }, "owner": { "type": "string", "maxLength": 64 }, "transport": { "type": "object", "properties": { "type": { "type": "string", "enum": ["stdio", "http"] }, "command": { "type": "string" }, "args": { "type": "array", "items": { "type": "string" } }, "url": { "type": "string" } }, "required": ["type"] } }, "required": ["slug", "display", "transport"] }), kind: Kind::Write, verify: &["slug"] },
            Tool { name: "mcp_list", reach: Reach::Local("/var/lib/losos/tag/mcps.json"), description: "List the MCP servers registered on this box that the token's person may see. Read-only; no command arguments or credentials are added.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
            Tool { name: "mcp_remove", reach: Reach::Local("/var/lib/losos/tag/mcps.json"), description: "Remove one MCP server you registered (an administrator removes anyone's). This cannot be undone from here: ask the person first, then pass confirm with this tool's name. The validation reads the registry back to confirm it is gone.", schema: json!({ "type": "object", "properties": { "slug": { "type": "string", "maxLength": 48 }, "confirm": { "type": "string", "const": "mcp_remove", "description": "This tool's own name, passed once the person agreed to the call." } }, "required": ["slug", "confirm"] }), kind: Kind::Destructive, verify: &["slug"] },
            Tool { name: "store_installed_services", reach: Reach::Local("/var/lib/losos/store/installed.json"), description: "Read-only: list the services installed from this box's store, with names and sources. Settings that may hold secrets are left out, and a store that has never installed anything answers an empty list.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
            Tool { name: "skill_list", reach: Reach::Local("tagView"), description: "Read-only: list the skills an ask may name. A skill is prose instruction, not a callable tool; it never widens an ask's clearance.", schema: json!({ "type": "object" }), kind: Kind::Read, verify: &[] },
        ]
    }
}
