//! The tools this server answers itself: the MCP registry beside
//! `tag.json`, the store's installed records and the skills. The token
//! still says who calls, as the box answers it.

use losos_ctl::agents::{GrantFile, Grants, Refusal};
use losos_ctl::tag::mcps::{self, McpEntry, Transport};
use serde_json::{json, Value};

use crate::envelope::Outcome;
use crate::graph::Graph;
use crate::request::Request;
use crate::tools::{Kind, Tool};
use crate::trouble::Trouble;

/// One call of such a tool, by the person of the token.
pub(crate) struct Local<'a> {
    args: &'a Value,
    who: String,
    admin: bool,
    /// What the person lets their AI tools do, when one of them calls.
    grants: Option<Grants>,
}

impl Local<'_> {
    /// Calls `tool`.
    pub(crate) fn call(tool: &Tool, args: &Value, graph: &Graph) -> Result<Outcome, Trouble> {
        let me = graph.field("whoami", &json!({}))?;
        let local = Local::of(&me, args, &GrantFile::from_env())?;
        local.permit(tool)?;
        local.run(tool, graph)
    }

    /// The call as `me`, the box's answer to who the token is.
    pub(crate) fn of<'a>(
        me: &Value,
        args: &'a Value,
        grants: &GrantFile,
    ) -> Result<Local<'a>, Trouble> {
        let admin = me["admin"].as_bool().unwrap_or(false);
        let who = match me["name"].as_str().unwrap_or("") {
            "" if admin => "admin",
            "" => {
                let why = "the token carries no person to own an MCP";
                return Err(Trouble::Unreached(why.into()));
            }
            named => named,
        };
        let agent = me["companion"] == true;
        Ok(Local {
            args,
            who: who.to_string(),
            admin,
            grants: agent.then(|| grants.of(who)),
        })
    }

    /// Refuses what the box would refuse of one of its own routes: a write
    /// the person did not grant, and a destructive call not confirmed.
    pub(crate) fn permit(&self, tool: &Tool) -> Result<(), Trouble> {
        if tool.kind() == Kind::Read {
            return Ok(());
        }
        if self.grants.is_some_and(|grants| !grants.write()) {
            return Err(Trouble::ungranted(&Refusal::ReadOnly));
        }
        let destructive = tool.kind() == Kind::Destructive;
        Request::confirmed(tool.name(), destructive, self.args.get("confirm"))
            .map(drop)
            .map_err(Trouble::Unreached)
    }

    fn run(&self, tool: &Tool, graph: &Graph) -> Result<Outcome, Trouble> {
        match tool.name() {
            "mcp_install" => self.install().map_err(Trouble::Unreached),
            "mcp_remove" => self.remove().map_err(Trouble::Unreached),
            "mcp_list" => Ok(Outcome::read(
                json!({ "entries": mcps::load().list(&self.who, self.admin) }),
            )),
            "store_installed_services" => Ok(Outcome::read(mcps::store_installed())),
            "skill_list" => {
                let state = graph.field(tool.reach().route(), &json!({}))?;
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
        let entry = McpEntry::build()
            .slug(slug.to_string())
            .display(self.text("display")?.to_string())
            .transport(transport)
            .enabled(self.args["enabled"].as_bool().unwrap_or(true))
            .owner(if owner.is_empty() { &self.who } else { owner }.to_string())
            .granted(Vec::new())
            .done();
        mcps::install(&self.who, self.admin, entry)?;
        let kept = mcps::load().find(slug).cloned();
        Ok(Outcome::build()
            .answer(json!({ "ok": true, "slug": slug }))
            .matched(kept.is_some())
            .document(json!(kept))
            .done())
    }

    /// Removed, and looked for once more.
    fn remove(&self) -> Result<Outcome, String> {
        let slug = self.text("slug")?;
        mcps::remove(&self.who, self.admin, slug)?;
        let gone = mcps::load().find(slug).is_none();
        Ok(Outcome::build()
            .answer(json!({ "ok": true, "slug": slug }))
            .document(json!({ "slug": slug, "removed": gone }))
            .matched(gone)
            .done())
    }
}
