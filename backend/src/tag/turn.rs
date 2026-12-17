//! One ask's turn: the box's own model answers the prompt, calling the
//! box's tools through [`super::tools`], and the mesh's head answers when the
//! box cannot. The queue ([`super::queue`]) runs one turn at a time.

use std::sync::Arc;

use serde_json::Value;

use super::mesh::MeshHead;
use super::queue::{Job, Runner};
use super::tools::{unsloth_turn, Dispatch};
use crate::tag::{Skill, Visibility};

/// One ask's turn output: the final answer, any **thinking trace** the
/// model emitted (empty when it emits none), and the tool calls it already
/// completed on the way there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnResult {
    pub answer: String,
    pub thinking: String,
    pub tool_calls: Vec<crate::chat::AgentToolCall>,
}

/// Bridge the self-hosted model's reply to the chat's wire type without
/// changing either one: completed calls only, in the order the model made
/// them.
pub(crate) fn turn_result(reply: crate::tag::unsloth::Reply) -> TurnResult {
    TurnResult {
        answer: reply.answer,
        thinking: reply.thinking,
        tool_calls: reply
            .tool_calls
            .into_iter()
            .map(|call| crate::chat::AgentToolCall {
                id: call.id,
                name: call.name,
                arguments: call.arguments,
            })
            .collect(),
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
    let state = tag.state();
    let assistant = state
        .assistants
        .iter()
        .find(|a| format!("{}{}", crate::tag::TAG_PREFIX, a.slug) == job.assistant)
        .cloned();
    let (material, wanted) = match job.material.as_ref() {
        // The route's own shape: hits and the skills the ask named.
        Some(doc) if doc.get("hits").is_some() => (
            built_material(&doc["hits"]),
            doc.get("skills")
                .and_then(serde_json::Value::as_array)
                .map(|skills| {
                    skills
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
        ),
        Some(material) => (built_material(material), Vec::new()),
        None => (String::new(), Vec::new()),
    };
    let wanted = wanted
        .into_iter()
        .map(|slug| {
            state
                .skills
                .iter()
                .find(|s| s.slug == slug)
                .cloned()
                .ok_or_else(|| format!("no such skill: {slug}"))
        })
        .collect::<Result<Vec<Skill>, String>>()?;
    let knew: Vec<&Skill> = wanted.iter().collect();
    // The material was already gathered at this clearance; a tool's own
    // reads are graded by the same number below.
    let clearance = state.clearance_of(assistant.as_ref(), &job.person);
    let dispatch = Dispatch {
        tag: tag.as_ref(),
        assistant: assistant.as_ref(),
        person: &job.person,
        rooms: &job.rooms,
        clearance,
    };
    let lang = std::env::var("LOSOS_TAG_LANG").unwrap_or_else(|_| "en".into());
    if !material.trim().is_empty() {
        say("is reading what it found");
    }
    let system = crate::tag::system_prompt(assistant.as_ref(), &knew, &lang);
    let prompt = join_prompt(&system, &material, &job.question);
    // The mesh's head is another machine: it sees the material only when
    // the ask read at public clearance, so nothing graded leaves the box.
    let shared = match clearance {
        Visibility::Public => material.as_str(),
        _ => "",
    };
    let mesh_prompt = join_prompt(&system, shared, &job.question);
    say("is writing");
    // The bot's own model, else the box-wide, else best-TPS default.
    let model = assistant
        .as_ref()
        .map(|a| a.model.trim())
        .filter(|m| !m.is_empty())
        .map(str::to_string)
        .or_else(|| config.model.clone());
    let unsloth = crate::tag::unsloth::Unsloth::from_env(model.as_deref())?;
    match unsloth
        .ensure_model(say)
        .and_then(|()| unsloth_turn(&unsloth, &prompt, say, &dispatch))
    {
        // Our built-in dispatcher consumes model tool calls internally
        // (bounded, local-only); chat-facing `tool_calls` stays empty
        // for Unsloth, while `turn_result` keeps main's wire type.
        Ok(reply) => Ok(turn_result(reply)),

        Err(local) => match config.mesh_url.as_deref() {
            // The box could not answer itself; a mesh lender on our
            // own infra answers, never a hosted third party.
            Some(url) => MeshHead {
                url,
                model: config.mesh_model.as_deref().unwrap_or(&unsloth.model),
            }
            .turn(&mesh_prompt)
            .map(|answer| TurnResult {
                answer,
                thinking: String::new(),
                tool_calls: Vec::new(),
            })
            .map_err(|mesh| format!("the box: {local}; the mesh: {mesh}")),
            None => Err(local),
        },
    }
}

/// The turn's material from the job's gathered search.
fn built_material(value: &Value) -> String {
    let hits = value
        .as_array()
        .map(|hits| {
            hits.iter()
                .map(|hit| {
                    let path = hit["path"].as_str().unwrap_or("");
                    let lines = hit["snippet"]
                        .as_array()
                        .map(|lines| {
                            lines
                                .iter()
                                .filter_map(Value::as_str)
                                .collect::<Vec<_>>()
                                .join("")
                        })
                        .unwrap_or_default();
                    format!("{path}\n{lines}")
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    hits.join("\n\n")
}

pub(crate) fn join_prompt(system: &str, material: &str, question: &str) -> String {
    format!("{system}\n\n<material>{material}</material>\n\nQuestion: {question}")
}
