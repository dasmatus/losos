//! The anchor plugin: `/api/anchor`, OpenBot-style teammate agents the
//! person chats with in sessions.
//!
//! The anchor bot's chat is a roster and a room: named agents (a slug, a
//! display name, a title, a short description), one session per chat with
//! the agents as its members, and every turn an agent reads the recent
//! history, may use one tool (the box's time, the roster, a message to
//! another session it belongs to), and its answer lands in the session
//! like a person's message does. This plugin keeps those shapes on lososd
//! and asks the box's own model on loopback for the answers, the same way
//! the assistant plugin (`plugins/assistant`) does: the words never leave
//! the box, and one model run at a time (the manifest's `jobs: 1`) so the
//! worst box LosOS runs on is not slowed twice over.
//!
//! A turn is a job: `POST .../messages` answers at once with a turn id,
//! the job runs the loop, and the page polls
//! `GET .../turns/{turnId}`. Messages from both sides are kept for the
//! session's life; the turn itself is kept an hour for the page to read.

pub mod model;

use losos_plugin::{cache, clock, config, http, jobs, random, Caller, Plugin, Request, Response};
use model::{Agent, Kept, Message, Session, Turn};
use serde_json::{json, Value};

/// How long agents, sessions and messages stay on the box.
const KEEP_SECS: u32 = 30 * 24 * 3600;
/// How long a finished turn is kept for the page to read.
const TURN_SECS: u32 = 3600;
/// How many messages one session keeps.
const MAX_SESSION_MESSAGES: usize = 200;

fn base_url() -> Option<String> {
    let url = config::get_or("url", "");
    let url = url.trim().trim_end_matches('/');
    // Loopback only: the session is the person's.
    (url.starts_with("http://127.") || url.starts_with("http://localhost")).then(|| url.to_string())
}

fn model_name() -> String {
    config::get_or("model", "gemma3:4b") // must match losos.assistant.model
}

fn context() -> u32 {
    config::get_or("context", "8192")
        .trim()
        .parse()
        .unwrap_or(8192)
}

/// Who a session or turn belongs to: the person, or the spare key.
fn owner(caller: &Caller) -> Option<String> {
    match caller.person() {
        Some(p) => Some(p.name.clone()),
        None if caller.is_admin() => Some(caller.name().to_string()),
        None => None,
    }
}

/// An id the page may send back.
fn new_id() -> String {
    random::hex(12)
}

// ── The cache's shapes ───────────────────────────────────────────────────

fn agents_key() -> String {
    "anchor/agents".into()
}

fn session_key(id: &str) -> String {
    format!("anchor/sessions/{id}")
}

fn messages_key(id: &str) -> String {
    format!("anchor/sessions/{id}/messages")
}

fn index_key(owner: &str) -> String {
    format!("anchor/index/{}", owner.replace('/', "_"))
}

fn turn_key(id: &str) -> String {
    format!("anchor/turns/{id}")
}

fn stop_key(id: &str) -> String {
    format!("anchor/stop/{id}")
}

fn agents() -> Vec<Agent> {
    cache::get_json::<Vec<Agent>>(&agents_key()).unwrap_or_default()
}

fn save_agents(list: &[Agent]) {
    cache::set_json(&agents_key(), &list.to_vec(), KEEP_SECS);
}

fn read_session(id: &str) -> Option<Session> {
    if !model::valid_id(id) {
        return None;
    }
    cache::get_json::<Session>(&session_key(id))
}

fn read_messages(id: &str) -> Vec<Message> {
    cache::get_json::<Vec<Message>>(&messages_key(id)).unwrap_or_default()
}

fn append_message(session_id: &str, message: &Message) {
    let mut list = read_messages(session_id);
    list.push(message.clone());
    let start = list.len().saturating_sub(MAX_SESSION_MESSAGES);
    cache::set_json(
        &messages_key(session_id),
        &list[start..].to_vec(),
        KEEP_SECS,
    );
}

fn sessions_of(who: &str) -> Vec<Session> {
    let ids = cache::get_json::<Vec<String>>(&index_key(who)).unwrap_or_default();
    ids.iter().filter_map(|id| read_session(id)).collect()
}

fn remember_session(who: &str, session: &Session) {
    let key = index_key(who);
    let mut ids = cache::get_json::<Vec<String>>(&key).unwrap_or_default();
    if !ids.contains(&session.id) {
        ids.push(session.id.clone());
    }
    cache::set_json(&key, &ids, KEEP_SECS);
}

fn turn(req: &Request) -> Result<Kept, Response> {
    let turn_id = req.param("turnId").unwrap_or("");
    let session_id = req.param("id").unwrap_or("");
    let who = owner(&req.caller).ok_or_else(|| Response::error(403, "sign in first"))?;
    if !model::valid_id(turn_id) {
        return Err(Response::error(404, "no such turn"));
    }
    let Some(session) = read_owned(session_id) else {
        return Err(Response::error(404, "no such session"));
    };
    if session.owner != who {
        return Err(Response::error(404, "no such session"));
    }
    match cache::get_json::<Kept>(&turn_key(turn_id)) {
        Some(kept) if kept.turn.session == session_id => Ok(kept),
        _ => Err(Response::error(404, "no such turn")),
    }
}

fn agent_of(slug: &str) -> Option<Agent> {
    agents().into_iter().find(|a| a.slug == slug)
}

// ── The routes ───────────────────────────────────────────────────────────

fn list_agents() -> Response {
    Response::ok(&json!({ "agents": agents() }))
}

fn put_agent(req: &Request) -> Response {
    if owner(&req.caller).is_none() {
        return Response::error(403, "sign in first");
    }
    let agent = match model::parse_agent(&req.json_value()) {
        Ok(a) => a,
        Err(model::Invalid(why)) => return Response::error(400, &why),
    };
    let mut list = agents();
    list.retain(|a| a.slug != agent.slug);
    list.push(agent);
    if list.len() > 16 {
        return Response::error(400, "a roster is at most 16 agents");
    }
    list.sort_by(|a, b| a.slug.cmp(&b.slug));
    save_agents(&list);
    Response::ok(&json!({ "ok": true }))
}

fn list_sessions(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let mut list = sessions_of(&who);
    list.sort_by_key(|s| std::cmp::Reverse(s.created));
    Response::ok(&json!({ "sessions": list }))
}

fn open_session(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let known = agents();
    let mut session = match model::parse_session(&req.json_value(), &known) {
        Ok(s) => s,
        Err(model::Invalid(why)) => return Response::error(400, &why),
    };
    session.id = new_id();
    session.created = clock::monotonic_ms() / 1000;
    let mut owned = OwnedSession {
        owner: who.clone(),
        session: session.clone(),
    };
    cache::set_json(&session_key(&session.id), &owned, KEEP_SECS);
    cache::set_json(
        &messages_key(&session.id),
        &Vec::<Message>::new(),
        KEEP_SECS,
    );
    remember_session(&who, &session);
    // The owner rides in the cache but never to the page.
    owned.owner = String::new();
    Response::json(
        201,
        &serde_json::to_value(&owned.session).unwrap_or_default(),
    )
}

/// The session as it sits in the cache: the page's fields plus the owner.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct OwnedSession {
    owner: String,
    #[serde(flatten)]
    session: Session,
}

fn read_owned(id: &str) -> Option<OwnedSession> {
    cache::get_json::<OwnedSession>(&session_key(id))
}

fn show_session(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let id = req.param("id").unwrap_or("");
    let Some(owned) = read_owned(id) else {
        return Response::error(404, "no such session");
    };
    if owned.owner != who {
        return Response::error(404, "no such session");
    }
    Response::ok(&json!({
        "session": owned.session,
        "messages": read_messages(id),
    }))
}

fn post_message(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    if base_url().is_none() {
        return Response::error(404, "this box runs no language model");
    }
    let id = req.param("id").unwrap_or("");
    let Some(owned) = read_owned(id) else {
        return Response::error(404, "no such session");
    };
    if owned.owner != who {
        return Response::error(404, "no such session");
    }
    let (text, wanted) = match model::parse_message(&req.json_value()) {
        Ok(m) => m,
        Err(model::Invalid(why)) => return Response::error(400, &why),
    };
    let slug = match model::turn_agent(wanted.as_deref(), &owned.session.members) {
        Ok(slug) => slug,
        Err(model::Invalid(why)) => return Response::error(400, &why),
    };
    let Some(agent) = agent_of(&slug) else {
        return Response::error(404, "no agent called that");
    };
    let message = Message {
        id: new_id(),
        kind: "person".into(),
        author: who.clone(),
        text,
        at: clock::monotonic_ms() / 1000,
    };
    append_message(id, &message);
    let turn_id = new_id();
    let kept = Kept {
        owner: who,
        turn: Turn {
            id: turn_id.clone(),
            session: id.to_string(),
            agent: agent.slug.clone(),
            state: "queued".into(),
            reply: String::new(),
            tool: None,
            error: None,
        },
    };
    cache::set_json(&turn_key(&turn_id), &kept, TURN_SECS);
    let input = serde_json::to_vec(&json!({ "turn": turn_id })).unwrap_or_default();
    if let Err(e) = jobs::spawn("turn", &input) {
        losos_plugin::log::info(&format!("a turn waits: {e}"));
        return Response::json(
            429,
            &json!({ "error": "the box's AI is answering another turn", "busy": true }),
        );
    }
    Response::json(202, &serde_json::to_value(&kept.turn).unwrap_or_default())
}

fn show_turn(req: &Request) -> Response {
    match turn(req) {
        Ok(kept) => Response::ok(&serde_json::to_value(&kept.turn).unwrap_or_default()),
        Err(r) => r,
    }
}

fn stop_turn(req: &Request) -> Response {
    let mut kept = match turn(req) {
        Ok(kept) => kept,
        Err(r) => return r,
    };
    cache::set(&stop_key(&kept.turn.id), b"1", TURN_SECS);
    if kept.turn.state == "queued" || kept.turn.state == "running" {
        kept.turn.state = "stopped".into();
        cache::set_json(&turn_key(&kept.turn.id), &kept, TURN_SECS);
    }
    Response::ok(&serde_json::to_value(&kept.turn).unwrap_or_default())
}

// ── The turn's loop ──────────────────────────────────────────────────────

/// One round of the model's answer, asked again after a tool.
fn ask_model(messages: &[Value]) -> Result<String, String> {
    let url = base_url().ok_or("this box runs no language model")?;
    let answer = http::Request::post(&format!("{url}/api/chat"))
        .json(&model::chat_body(&model_name(), context(), messages))
        // The whole job but ten seconds: the first token can be minutes
        // away on two old cores reading the history.
        .timeout_ms(1_790_000)
        .fetch(1024 * 1024)
        .map_err(|e| format!("the model did not answer: {e}"))?;
    if !answer.is_success() {
        return Err(format!("the model answered {}", answer.status));
    }
    let v = answer
        .json::<Value>()
        .ok_or_else(|| "the model's answer was not JSON".to_string())?;
    model::answer_of(&v).ok_or_else(|| "the model's answer had no text".into())
}

/// A tool the turn used, run on the box: the time, the roster, or one
/// message to another session the agent belongs to.
fn run_tool(agent: &Agent, name: &str, args: &Value, here: &str) -> Result<String, String> {
    match name {
        "now" => Ok(iso_now()),
        "list_agents" => Ok(serde_json::to_string(&agents()).unwrap_or_default()),
        "send_message" => {
            let target = args["session"].as_str().unwrap_or("").trim().to_string();
            let text = model::clean(args["text"].as_str().unwrap_or(""));
            if !model::valid_id(&target) {
                return Err("send_message needs a session id".into());
            }
            if target == here {
                return Err("send_message sends to another session".into());
            }
            let Some(other) = read_owned(&target) else {
                return Err("no such session".into());
            };
            if !other.session.members.contains(&agent.slug) {
                return Err("the agent is not a member of that session".into());
            }
            if text.is_empty() {
                return Err("send_message needs a text".into());
            }
            append_message(
                &target,
                &Message {
                    id: new_id(),
                    kind: "agent".into(),
                    author: agent.display.clone(),
                    text,
                    at: clock::monotonic_ms() / 1000,
                },
            );
            Ok("sent".into())
        }
        _ => Err("no such tool".into()),
    }
}

/// The box's time, as far as the plugin sees it: seconds since the epoch,
/// so the model never invents a date.
fn iso_now() -> String {
    let secs = clock::monotonic_ms() / 1000;
    format!("unix {secs}")
}

pub struct AnchorPlugin;

impl Plugin for AnchorPlugin {
    fn handle(req: Request) -> Response {
        match (req.method.as_str(), req.route.as_str()) {
            ("GET", "/api/anchor/agents") => list_agents(),
            ("POST", "/api/anchor/agents") => put_agent(&req),
            ("GET", "/api/anchor/sessions") => list_sessions(&req),
            ("POST", "/api/anchor/sessions") => open_session(&req),
            ("GET", "/api/anchor/sessions/{id}") => show_session(&req),
            ("POST", "/api/anchor/sessions/{id}/messages") => post_message(&req),
            ("GET", "/api/anchor/sessions/{id}/turns/{turnId}") => show_turn(&req),
            ("DELETE", "/api/anchor/sessions/{id}/turns/{turnId}") => stop_turn(&req),
            _ => Response::error(404, "not found"),
        }
    }

    fn run(kind: &str, input: &[u8]) {
        if kind != "turn" {
            return;
        }
        let Ok(doc) = serde_json::from_slice::<Value>(input) else {
            return;
        };
        let Some(turn_id) = doc["turn"].as_str().map(str::to_string) else {
            return;
        };
        let Some(mut kept) = cache::get_json::<Kept>(&turn_key(&turn_id)) else {
            return;
        };
        match run_turn(&mut kept) {
            Ok(()) => {}
            Err(why) => {
                losos_plugin::log::warn(&format!("a turn failed: {why}"));
                kept.turn.state = "failed".into();
                kept.turn.error = Some(why);
            }
        }
        if cache::get(&stop_key(&turn_id)).is_some() {
            kept.turn.state = "stopped".into();
        }
        cache::set_json(&turn_key(&turn_id), &kept, TURN_SECS);
    }
}

/// The loop: read the history, ask the model, use one tool if it asked,
/// and the last words land in the session as the agent's message.
fn run_turn(kept: &mut Kept) -> Result<(), String> {
    let (session_id, slug) = (kept.turn.session.clone(), kept.turn.agent.clone());
    let agent = agent_of(&slug).ok_or("the agent left the roster")?;
    kept.turn.state = "running".into();
    cache::set_json(&turn_key(&kept.turn.id), kept, TURN_SECS);
    let mut messages = model::build_messages(&agent, &read_messages(&session_id));
    for _ in 0..model::MAX_TOOL_ROUNDS {
        if cache::get(&stop_key(&kept.turn.id)).is_some() {
            return Ok(());
        }
        let reply = ask_model(&messages)?;
        match model::parse_tool(&reply) {
            Some((name, args)) => {
                kept.turn.tool = Some(name.clone());
                cache::set_json(&turn_key(&kept.turn.id), kept, TURN_SECS);
                let result = run_tool(&agent, &name, &args, &session_id)?;
                messages.push(json!({ "role": "assistant", "content": reply }));
                messages.push(json!({
                    "role": "tool",
                    "content": format!("Tool {name} returned: {result}"),
                }));
                kept.turn.tool = None;
            }
            None => {
                kept.turn.state = "done".into();
                kept.turn.reply = model::clean(&reply);
                append_message(
                    &session_id,
                    &Message {
                        id: new_id(),
                        kind: "agent".into(),
                        author: agent.display.clone(),
                        text: kept.turn.reply.clone(),
                        at: clock::monotonic_ms() / 1000,
                    },
                );
                return Ok(());
            }
        }
    }
    Err("the turn used its tools and still did not answer".into())
}

losos_plugin::export!(AnchorPlugin);
