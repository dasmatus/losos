//! The tools this server answers itself: the MCP registry beside
//! `tag.json`, the store's installed records and the skills. The token
//! still says who calls, as the box answers it.

use alloc::format;
use alloc::string::String;

use losos_agents_core::{Grants, Refusal};
use serde_json::{json, Value};

use crate::caller::Caller;
use crate::envelope::Outcome;
use crate::graph::Graph;
use crate::registry::{NewServer, Registry};
use crate::request::Request;
use crate::tools::{Kind, Tool};
use crate::trouble::Trouble;

/// One call of such a tool, by the person of the token.
pub(crate) struct Local<'call, Kept> {
    args: &'call Value,
    caller: Caller,
    /// What the person lets their AI tools do, when one of them calls.
    grants: Option<Grants>,
    registry: &'call Kept,
}

impl<'call, Kept: Registry> Local<'call, Kept> {
    /// Calls `tool`.
    pub(crate) fn call(
        tool: &Tool,
        args: &'call Value,
        graph: Graph,
        registry: &'call Kept,
    ) -> Result<Outcome, Trouble> {
        let me = graph.field("whoami", &json!({}))?;
        let local = Self::of(&me, args, registry)?;
        local.permit(tool)?;
        local.run(tool, graph)
    }

    /// The call as `me`, the box's answer to who the token is.
    pub(crate) fn of(
        me: &Value,
        args: &'call Value,
        registry: &'call Kept,
    ) -> Result<Self, Trouble> {
        let nobody = "the token carries no person to own an MCP";
        let caller = Caller::of(me).ok_or_else(|| Trouble::Unreached(nobody.into()))?;
        let grants = caller.is_agent().then(|| registry.grants(caller.name()));
        Ok(Self {
            args,
            caller,
            grants,
            registry,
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
        Request::confirm(tool.name(), destructive, self.args.get("confirm"))
            .map(drop)
            .map_err(Trouble::Unreached)
    }

    fn run(&self, tool: &Tool, graph: Graph) -> Result<Outcome, Trouble> {
        match tool.name() {
            "mcp_install" => self.install().map_err(Trouble::Unreached),
            "mcp_remove" => self.remove().map_err(Trouble::Unreached),
            "mcp_list" => Ok(Outcome::read(
                json!({ "entries": self.registry.visible(&self.caller) }),
            )),
            "store_installed_services" => Ok(Outcome::read(self.registry.store_installed())),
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
        let transport = self.registry.transport(transport)?;
        let slug = self.text("slug")?;
        let owner = match self.text("owner").unwrap_or("") {
            "" => self.caller.name(),
            named => named,
        };
        let enabled = self.args["enabled"].as_bool().unwrap_or(true);
        let server = NewServer::new(slug, self.text("display")?, transport, owner);
        self.registry
            .install(&self.caller, &server.enabled(enabled))?;
        let kept = self.registry.kept(slug);
        let matched = kept.is_some();
        let answer = json!({ "ok": true, "slug": slug });
        Ok(Outcome::written(answer, json!(kept), matched))
    }

    /// Removed, and looked for once more.
    fn remove(&self) -> Result<Outcome, String> {
        let slug = self.text("slug")?;
        self.registry.remove(&self.caller, slug)?;
        let gone = self.registry.kept(slug).is_none();
        let answer = json!({ "ok": true, "slug": slug });
        let document = json!({ "slug": slug, "removed": gone });
        Ok(Outcome::written(answer, document, gone))
    }
}
