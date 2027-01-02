//! The tools a turn may call: the box's graded search, the read-only views
//! of the tag's own setup, and each MCP granted to the assistant. Which of
//! them run is `losos_ai_core::tag::rights`'s to say.

use serde_json::{json, Value};

use losos_ai_core::tag::model::{Function, Reply, ToolCall};
use losos_ai_core::tag::prompts::Prompts;
use losos_ai_core::tag::rights::{Rights, ToolRun};
use losos_ai_core::tag::tool_loop::ToolLoop;

use super::unsloth::Unsloth;
use crate::tag::mcps::Registry;
use crate::tag::store_mcps::StoreDir;
use crate::tag::{Assistant, Reader, Visibility};

/// The rights a tool call runs with. The assistant is the allowlist of
/// MCP slugs; the clearance grades what a search may read.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Dispatch<'a> {
    tag: &'a crate::tag::Tag,
    assistant: Option<&'a Assistant>,
    person: &'a str,
    /// The rooms the asker had joined ([`super::queue::Job::rooms`]).
    rooms: &'a [String],
    clearance: Visibility,
}

impl<'a> Dispatch<'a> {
    fn rights(&self, registry: &'a Registry) -> Rights<'a> {
        Rights::build()
            .assistant(self.assistant)
            .clearance(self.clearance)
            .registry(registry)
            .done()
    }

    /// One tool call, under the assistant's rights.
    fn run(&self, call: &ToolCall, registry: &Registry) -> Result<String, String> {
        let (own, arguments) = match self.rights(registry).allow(call)? {
            ToolRun::Own(own, arguments) => (own, arguments),
            ToolRun::Mcp {
                entry,
                tool,
                arguments,
            } => return crate::tag::mcps::call_tool(entry, &tool, &arguments),
        };
        match own {
            Function::Search => self.search(&arguments),
            Function::InstalledServices => {
                serde_json::to_string(&crate::tag::mcps::store_installed())
                    .map_err(|e| format!("the store answer: {e}"))
            }
            Function::TagConfig => Ok(self.tag.state().config_text(self.person)),
            Function::SkillList => Ok(self.tag.state().skills_text(self.person)),
        }
    }

    /// `losos_search` reads the room cache at the ask's own clearance. Box
    /// files, repositories and mail were front-loaded into `<material>`; the
    /// tool cannot reach behind the route that gathered them.
    fn search(&self, arguments: &Value) -> Result<String, String> {
        let terms = Rights::search_terms(arguments)?;
        let hits = self.tag.events().find(&terms, crate::textsearch::MAX_HITS);
        let reader = Reader::default()
            .with_name(self.person.to_string())
            .with_rooms(self.rooms.iter().cloned().collect());
        let found = self
            .tag
            .search(&reader, self.clearance, &[], &[], vec![], hits);
        serde_json::to_string(&json!({ "hits": found }))
            .map_err(|e| format!("the search answer: {e}"))
    }
}

/// One streamed turn on the box's own model, raw HTTP, with native tool
/// calling and a thinking trace. No key, loopback only.
pub(super) fn unsloth_turn(
    unsloth: &Unsloth,
    prompts: &Prompts,
    say: &dyn Fn(&str),
    ctx: &Dispatch<'_>,
) -> Result<Reply, String> {
    let registry = StoreDir::registry();
    let offered = crate::tag::unsloth::Unsloth::tools_for(&registry);
    // A model that cannot call tools gets none; an assistant that has not
    // been granted an MCP never sees its functions either. A greeting
    // needs none.
    let tools: Vec<Value> = if unsloth.supports_tools() && !prompts.small_talk() {
        let rights = ctx.rights(&registry);
        offered
            .into_iter()
            .filter(|tool| rights.offers(tool))
            .collect()
    } else {
        Vec::new()
    };
    tool_loop(
        say,
        ToolLoop::usual_rounds(),
        &tools,
        ToolLoop::opening(prompts.system(), prompts.local(), &tools),
        ctx,
        &registry,
        |messages, tools, say| unsloth.chat_messages(messages, tools, say),
    )
}

/// The bounded tool round-trip ([`ToolLoop`]), with a pluggable chat so a
/// test can be a model.
/// # Errors
/// When the chat itself fails.
pub fn tool_loop<F>(
    say: &dyn Fn(&str),
    max_rounds: u8,
    tools: &[Value],
    messages: Vec<Value>,
    ctx: &Dispatch<'_>,
    registry: &Registry,
    chat: F,
) -> Result<Reply, String>
where
    F: FnMut(&[Value], &[Value], &dyn Fn(&str)) -> Result<Reply, String>,
{
    ToolLoop::build()
        .most_rounds(max_rounds)
        .tools(tools)
        .say(say)
        .done()
        .run(messages, |call| ctx.run(call, registry), chat)
}
