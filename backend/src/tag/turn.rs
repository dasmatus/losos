//! One ask's turn: the box's own model answers the prompt, calling the
//! box's tools through [`super::tools`], and the mesh's head answers when the
//! box cannot. The queue ([`super::queue`]) runs one turn at a time.

use std::sync::Arc;

use losos_ai_core::tag::model::Manner;
use losos_ai_core::tag::turn_setup::TurnSetup;

use super::handbook::TagHandbook;
use super::mesh::{MeshHead, MeshTurn};
use super::queue::{Job, MadeFrom, Runner};
use super::tools::{unsloth_turn, Dispatch};

/// One ask's turn output: the final answer, any **thinking trace** the
/// model emitted (empty when it emits none), and the tool calls it already
/// completed on the way there.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(answer, thinking, tool_calls), copy(made_from), build)]
pub struct TurnResult {
    answer: String,
    thinking: String,
    tool_calls: Vec<crate::chat::AgentToolCall>,
    made_from: MadeFrom,
    /// Links to what it read of the handbook; empty when it read none.
    links: String,
}

impl TurnResult {
    /// The answer as a room sees it, with the links under it.
    pub(super) fn posted(&self) -> String {
        if self.links.is_empty() {
            return self.answer.clone();
        }
        format!("{}\n\n{}", self.answer, self.links)
    }
}

/// Bridge the self-hosted model's reply to the chat's wire type without
/// changing either one: completed calls only, in the order the model made
/// them.
pub(crate) fn turn_result(reply: &crate::tag::unsloth::Reply) -> TurnResult {
    TurnResult {
        answer: reply.answer().clone(),
        thinking: reply.thinking().clone(),
        tool_calls: reply
            .tool_calls()
            .iter()
            .map(|call| {
                crate::chat::AgentToolCall::build()
                    .id(call.id().clone())
                    .name(call.name().clone())
                    .arguments(call.arguments().clone())
                    .done()
            })
            .collect(),
        made_from: MadeFrom::default(),
        links: String::new(),
    }
}

/// The reducer that one ask's turn calls for: the material it holds. For
/// tests to build without a homeserver or a model.
pub type Turn = fn(&Runner, &Job, u8) -> Result<String, String>;

/// One ask's turn, on the box's own model: raw HTTP to the
/// OpenAI-compatible endpoint on loopback (`crate::tag::unsloth`),
/// keyless, with native tool calling, streaming and a thinking trace.
/// Every ask takes this one loop, from Chat, a call or a page; when the
/// box cannot answer and the network has a model group, the mesh's head
/// answers the same prompt. No hosted endpoint.
/// # Errors
/// When no model answered.
pub fn turn(
    tag: &Arc<crate::tag::Tag>,
    config: &Runner,
    job: &Job,
    say: &dyn Fn(&str),
) -> Result<TurnResult, String> {
    let setup = TurnSetup::of(&tag.state(), job)?;
    let dispatch = Dispatch::build()
        .tag(tag.as_ref())
        .assistant(setup.assistant().as_ref())
        .person(job.person())
        .rooms(job.rooms())
        .clearance(setup.clearance())
        .done();
    let lang = std::env::var("LOSOS_TAG_LANG").unwrap_or_else(|_| "en".into());
    let handbook = TagHandbook::for_question(job.question(), &lang);
    let system = handbook.under(&setup.system_prompt(job.question(), &lang));
    let prompts = tag.prompts(job, &system, setup.clearance());
    if prompts.has_material() || !handbook.is_empty() {
        say("is reading what it found");
    }
    say("is writing");
    let model = setup.model(config);
    let mut unsloth = crate::tag::unsloth::Unsloth::from_env(model.as_deref())?;
    unsloth.set_manner(Manner::of(prompts.small_talk(), !handbook.is_empty()));
    match unsloth
        .ensure_model(say)
        .and_then(|()| unsloth_turn(&unsloth, &prompts, say, &dispatch))
    {
        // Our built-in dispatcher consumes model tool calls internally
        // (bounded, local-only); chat-facing `tool_calls` stays empty
        // for Unsloth, while `turn_result` keeps main's wire type.
        Ok(reply) => Ok(TurnResult {
            made_from: prompts.made_from(reply.used_tools()),
            links: handbook.links(),
            ..turn_result(&reply)
        }),

        Err(local) => match (config.mesh_url().as_deref(), prompts.mesh()) {
            // The box could not answer itself; a mesh lender on our
            // own infra answers, never a hosted third party.
            (Some(url), Some(prompt)) => MeshTurn::new(MeshHead::new(
                url,
                config
                    .mesh_model()
                    .as_deref()
                    .unwrap_or(unsloth.at().model()),
            ))
            .answer(prompt)
            .map(|answer| TurnResult {
                answer,
                thinking: String::new(),
                tool_calls: Vec::new(),
                made_from: MadeFrom::Public,
                links: handbook.links(),
            })
            .map_err(|mesh| format!("the box: {local}; the mesh: {mesh}")),
            _ => Err(local),
        },
    }
}

#[cfg(test)]
mod tests;
