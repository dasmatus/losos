//! The tools this server answers itself: the MCP registry beside
//! `tag.json`, the store's installed records and the skills. The token
//! still says who calls, as the box answers it.

use losos_ctl::tag::mcps::{self, McpEntry, Transport};
use serde_json::{json, Value};

use crate::envelope::Outcome;
use crate::graph::{Graph, Trouble};
use crate::tools::Tool;

/// One call of such a tool, by the person of the token.
pub(crate) struct Local<'a> {
    args: &'a Value,
    who: String,
    admin: bool,
}

impl Local<'_> {
    /// Calls `tool`.
    pub(crate) fn call(tool: &Tool, args: &Value, graph: &Graph) -> Result<Outcome, Trouble> {
        let me = graph.field("whoami", &json!({}))?;
        let admin = me["admin"].as_bool().unwrap_or(false);
        let who = match me["name"].as_str().unwrap_or("") {
            "" if admin => "admin",
            "" => {
                let why = "the token carries no person to own an MCP";
                return Err(Trouble::Unreached(why.into()));
            }
            named => named,
        };
        let local = Local {
            args,
            who: who.to_string(),
            admin,
        };
        match tool.name {
            "mcp_install" => local.install().map_err(Trouble::Unreached),
            "mcp_remove" => local.remove().map_err(Trouble::Unreached),
            "mcp_list" => Ok(Outcome::read(
                json!({ "entries": mcps::load().list(&local.who, admin) }),
            )),
            "store_installed_services" => Ok(Outcome::read(mcps::store_installed())),
            "skill_list" => {
                let state = graph.field(tool.reach.route(), &json!({}))?;
                Ok(Outcome::read(json!({ "skills": state["skills"] })))
            }
            name => Err(Trouble::Unreached(format!(
                "no local tool is called {name}"
            ))),
        }
    }

    fn text(&self, field: &str) -> Result<&str, String> {
        let text = self.args.get(field).and_then(Value::as_str);
        text.ok_or_else(|| format!("an MCP needs {field}"))
    }

    /// Installed for the caller, and read back from the registry.
    fn install(&self) -> Result<Outcome, String> {
        let transport = self.args.get("transport").cloned();
        let transport = transport.ok_or("an MCP needs a transport")?;
        let transport: Transport =
            serde_json::from_value(transport).map_err(|why| format!("an MCP transport: {why}"))?;
        let slug = self.text("slug")?;
        let owner = self.text("owner").unwrap_or("");
        let entry = McpEntry {
            slug: slug.to_string(),
            display: self.text("display")?.to_string(),
            transport,
            enabled: self.args["enabled"].as_bool().unwrap_or(true),
            owner: if owner.is_empty() { &self.who } else { owner }.to_string(),
            granted: Vec::new(),
        };
        mcps::install(&self.who, self.admin, entry)?;
        let kept = mcps::load().find(slug).cloned();
        Ok(Outcome {
            answer: json!({ "ok": true, "slug": slug }),
            matched: kept.is_some(),
            document: json!(kept),
        })
    }

    /// Removed, and looked for once more.
    fn remove(&self) -> Result<Outcome, String> {
        let slug = self.text("slug")?;
        mcps::remove(&self.who, self.admin, slug)?;
        let gone = mcps::load().find(slug).is_none();
        Ok(Outcome {
            answer: json!({ "ok": true, "slug": slug }),
            document: json!({ "slug": slug, "removed": gone }),
            matched: gone,
        })
    }
}
