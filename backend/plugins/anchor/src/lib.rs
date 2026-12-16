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
//! Saved chat data (the roster, sessions, messages) lives in files under
//! the manifest's state directory, not in the cache, so a restart or a
//! full cache does not silently delete conversations. The cache keeps only
//! what is temporary: a turn's progress and the stop flag, an hour or so.
//! Every read-modify-write of the store holds the manifest's `anchor` lock,
//! so two requests or a request and a finishing turn cannot lose each
//! other's writes.
//!
//! A turn is a job: `POST .../messages` answers at once with a turn id,
//! the job runs the loop, and the page polls
//! `GET .../turns/{turn}`.

pub mod model;

use losos_plugin::{
    fs, http, Cache, Caller, Clock, Config, Fs, Jobs, Lock, Plugin, Random, Request, Response,
};
use model::{Agent, Kept, Message, Session, Turn};
use serde_json::{json, Value};

/// How long a finished turn is kept for the page to read.
const TURN_SECS: u32 = 3600;
/// How many messages one session keeps.
const MAX_SESSION_MESSAGES: usize = 200;
/// The shared roster's size.
const MAX_AGENTS: usize = 16;
/// Agents one person may hold of the shared roster: one person cannot
/// claim every slot.
const MAX_AGENTS_PER_PERSON: usize = 8;
/// Sessions one person keeps: a flood must not fill the box's disk or the
/// shared cache out from under everyone else.
const MAX_SESSIONS: usize = 16;
/// The whole turn's budget, under the manifest's `jobSecs` (1800 s) so the
/// turn saves a terminal state before the host's hard deadline kills it.
const TURN_BUDGET_MS: u64 = 1_700_000;
/// The lock every store read-modify-write holds.
const STORE_LOCK: &str = "anchor";

fn base_url() -> Option<String> {
    let url = Config::get_or("url", "");
    let url = url.trim().trim_end_matches('/');
    // Loopback only: the session is the person's.
    model::loopback_url(url).then(|| url.to_string())
}

fn model_name() -> String {
    Config::get_or("model", "qwen3.5:0.8b") // must match losos.ai.model
}

fn context() -> u32 {
    Config::get_or("context", "12288")
        .trim()
        .parse()
        .unwrap_or(12288)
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
    Random::hex(12)
}

// ── The store's files ───────────────────────────────────────────────────

/// Where saved chat data lives: the manifest's state directory.
fn state_dir() -> String {
    Config::get_or("state", "/var/lib/losos/anchor")
        .trim()
        .trim_end_matches('/')
        .to_string()
}

fn path(name: &str) -> String {
    Fs::join(&state_dir(), name)
}

/// A person's name as a file name: its bytes in hex, so any name is safe.
fn owner_file(who: &str) -> String {
    who.bytes().map(|b| format!("{b:02x}")).collect()
}

fn session_file(id: &str) -> String {
    format!("session-{id}.json")
}

fn messages_file(id: &str) -> String {
    format!("messages-{id}.json")
}

fn index_file(who: &str) -> String {
    format!("index-{}.json", owner_file(who))
}

fn read_json<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    let bytes = Fs::read_optional(&path(name)).ok().flatten()?;
    serde_json::from_slice(&bytes).ok()
}

/// Write one store file atomically; the state directory is made on first
/// use, since the manifest grants the directory but not its existence.
fn write_json<T: serde::Serialize>(name: &str, value: &T) -> Result<(), String> {
    let dir = state_dir();
    match Fs::exists(&dir) {
        Ok(true) => {}
        Ok(false) => Fs::create_dir(&dir, Some(0o700))
            .map_err(|e| format!("the anchor store cannot be made: {e}"))?,
        Err(e) => return Err(format!("the anchor store cannot be read: {e}")),
    }
    let bytes = serde_json::to_vec(value).map_err(|e| format!("a saved chat: {e}"))?;
    Fs::write(&path(name), &bytes, fs::WriteOptions::secret())
        .map_err(|e| format!("the anchor store cannot be written: {e}"))
}

/// Run one store read-modify-write under the shared lock.
fn guarded<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    Lock::with(STORE_LOCK, f).map_err(|e| format!("the anchor store is busy: {e}"))?
}

fn busy(why: &str) -> Response {
    Response::error(503, why)
}

// ── The store's shapes ─────────────────────────────────────────────────

/// An agent and whose profile it is: only its owner may rewrite it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct OwnedAgent {
    owner: String,
    #[serde(flatten)]
    agent: Agent,
}

fn agents() -> Vec<OwnedAgent> {
    read_json("agents.json").unwrap_or_default()
}

/// The roster, but a damaged file is an error, not an empty list: a
/// corrupt `agents.json` read as empty would drop every owner record and
/// let anyone overwrite another person's agent.
fn agents_strict() -> Result<Vec<OwnedAgent>, String> {
    let bytes = match Fs::read_optional(&path("agents.json")) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Ok(Vec::new()),
        Err(e) => return Err(format!("the anchor roster cannot be read: {e}")),
    };
    serde_json::from_slice(&bytes).map_err(|e| format!("the anchor roster is damaged: {e}"))
}

fn agent_of(slug: &str) -> Option<OwnedAgent> {
    agents().into_iter().find(|a| a.agent.slug == slug)
}

fn read_session(id: &str) -> Option<OwnedSession> {
    if !model::valid_id(id) {
        return None;
    }
    read_json(&session_file(id))
}

fn read_messages(id: &str) -> Vec<Message> {
    if !model::valid_id(id) {
        return Vec::new();
    }
    read_json(&messages_file(id)).unwrap_or_default()
}

fn write_messages(id: &str, list: &[Message]) -> Result<(), String> {
    write_json(&messages_file(id), &list.to_vec())
}

/// Append one message, capped, under the store lock.
fn append_message(session_id: &str, message: &Message) -> Result<(), String> {
    guarded(|| {
        let mut list = read_messages(session_id);
        list.push(message.clone());
        let start = list.len().saturating_sub(MAX_SESSION_MESSAGES);
        write_messages(session_id, &list[start..])
    })
}

fn index_of(who: &str) -> Vec<String> {
    read_json(&index_file(who)).unwrap_or_default()
}

fn sessions_of(who: &str) -> Vec<Session> {
    index_of(who)
        .iter()
        .filter_map(|id| read_session(id))
        // An index can be stale or restored from elsewhere: the session's
        // own owner is the authority, not the id list.
        .filter(|owned| owned.owner == who)
        .map(|owned| owned.session)
        .collect()
}

fn turn(req: &Request) -> Result<Kept, Response> {
    let turn_id = req.param("turn").unwrap_or("");
    let session_id = req.param("id").unwrap_or("");
    let who = owner(&req.caller).ok_or_else(|| Response::error(403, "sign in first"))?;
    if !model::valid_id(turn_id) {
        return Err(Response::error(404, "no such turn"));
    }
    let Some(session) = read_session(session_id) else {
        return Err(Response::error(404, "no such session"));
    };
    if session.owner != who {
        return Err(Response::error(404, "no such session"));
    }
    match Cache::get_json::<Kept>(&turn_key(turn_id)) {
        Some(kept) if kept.turn.session == session_id => Ok(kept),
        _ => Err(Response::error(404, "no such turn")),
    }
}

fn turn_key(id: &str) -> String {
    format!("anchor/turns/{id}")
}

fn stop_key(id: &str) -> String {
    format!("anchor/stop/{id}")
}

fn stopped(turn_id: &str) -> bool {
    Cache::get(&stop_key(turn_id)).is_some()
}

// ── The routes ───────────────────────────────────────────────────────────

fn list_agents() -> Response {
    let list: Vec<Agent> = agents().into_iter().map(|a| a.agent).collect();
    Response::ok(&json!({ "agents": list }))
}

fn put_agent(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let agent = match model::parse_agent(&req.json_value()) {
        Ok(a) => a,
        Err(model::Invalid(why)) => return Response::error(400, &why),
    };
    match Lock::with(STORE_LOCK, || {
        // Fail closed on a damaged roster: an empty list would drop every
        // owner record and let anyone overwrite another person's agent.
        let mut list = match agents_strict() {
            Ok(list) => list,
            Err(why) => return Response::error(503, &why),
        };
        if let Some(existing) = list.iter().find(|a| a.agent.slug == agent.slug) {
            if existing.owner != who {
                return Response::error(403, "that agent belongs to someone else");
            }
        } else if list.iter().filter(|a| a.owner == who).count() >= MAX_AGENTS_PER_PERSON {
            // The roster is shared: one person cannot hold every slot.
            return Response::error(400, "a person keeps at most 8 agents");
        }
        list.retain(|a| a.agent.slug != agent.slug);
        list.push(OwnedAgent {
            owner: who.clone(),
            agent,
        });
        if list.len() > MAX_AGENTS {
            return Response::error(400, "a roster is at most 16 agents");
        }
        list.sort_by(|a, b| a.agent.slug.cmp(&b.agent.slug));
        match write_json("agents.json", &list) {
            Ok(()) => Response::ok(&json!({ "ok": true })),
            Err(why) => busy(&why),
        }
    }) {
        Ok(r) => r,
        Err(e) => busy(&format!("the anchor store is busy: {e}")),
    }
}

/// DELETE /api/anchor/agents/{slug}: the owner frees the slot. Sessions
/// that had the agent as a member lose it; a session left with no
/// members is removed, since no turn could answer there.
fn delete_agent(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let slug = req.param("slug").unwrap_or("").trim().to_string();
    match Lock::with(STORE_LOCK, || {
        let mut list = agents();
        let Some(owned) = list.iter().find(|a| a.agent.slug == slug) else {
            return Response::error(404, "no agent called that");
        };
        if owned.owner != who {
            return Response::error(403, "that agent belongs to someone else");
        }
        list.retain(|a| a.agent.slug != slug);
        if let Err(why) = write_json("agents.json", &list) {
            return busy(&why);
        }
        // Every session naming the agent loses the member; the message
        // files of dropped sessions go too, so no litter is left behind.
        for person in list
            .iter()
            .map(|a| a.owner.clone())
            .collect::<std::collections::BTreeSet<_>>()
        {
            let mut ids = index_of(&person);
            let mut changed = false;
            ids.retain(|id| {
                let Some(session) = read_session(id) else {
                    return true;
                };
                let members: Vec<String> = session
                    .session
                    .members
                    .iter()
                    .filter(|m| m.as_str() != slug)
                    .cloned()
                    .collect();
                if members.len() == session.session.members.len() {
                    return true;
                }
                if members.is_empty() {
                    changed = true;
                    let _ = Fs::remove_if_present(&path(&session_file(id)));
                    let _ = Fs::remove_if_present(&path(&messages_file(id)));
                    return false;
                }
                let _ = write_json(
                    &session_file(id),
                    &OwnedSession {
                        owner: session.owner.clone(),
                        session: Session {
                            id: session.session.id.clone(),
                            name: session.session.name.clone(),
                            members,
                            created: session.session.created,
                        },
                    },
                );
                true
            });
            if changed {
                let _ = write_json(&index_file(&person), &ids);
            }
        }
        Response::ok(&json!({ "ok": true }))
    }) {
        Ok(r) => r,
        Err(e) => busy(&format!("the anchor store is busy: {e}")),
    }
}

fn list_sessions(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let mut list = sessions_of(&who);
    list.sort_by_key(|s| std::cmp::Reverse(s.created));
    Response::ok(&json!({ "sessions": list }))
}

/// The session as it sits in the store: the page's fields plus the owner.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct OwnedSession {
    owner: String,
    #[serde(flatten)]
    session: Session,
}

fn open_session(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let known: Vec<Agent> = match agents_strict() {
        // A damaged roster refuses new sessions too: its membership check
        // would be reading half a file.
        Ok(list) => list.into_iter().map(|a| a.agent).collect(),
        Err(why) => return Response::error(503, &why),
    };
    let mut session = match model::parse_session(&req.json_value(), &known) {
        Ok(s) => s,
        Err(model::Invalid(why)) => return Response::error(400, &why),
    };
    session.id = new_id();
    session.created = Clock::now();
    let owned = OwnedSession {
        owner: who.clone(),
        session: session.clone(),
    };
    match Lock::with(STORE_LOCK, || {
        let mut ids = index_of(&who);
        if ids.len() >= MAX_SESSIONS {
            return Response::error(400, "a person keeps at most 16 anchor sessions");
        }
        if let Err(why) = write_json(&session_file(&session.id), &owned) {
            return busy(&why);
        }
        if let Err(why) = write_messages(&session.id, &[]) {
            return busy(&why);
        }
        ids.push(session.id.clone());
        match write_json(&index_file(&who), &ids) {
            Ok(()) => Response::json(201, &serde_json::to_value(&session).unwrap_or_default()),
            Err(why) => busy(&why),
        }
    }) {
        Ok(r) => r,
        Err(e) => busy(&format!("the anchor store is busy: {e}")),
    }
}

/// DELETE /api/anchor/sessions/{id}: the owner frees the slot, and the
/// session's files go so no litter is left behind.
fn delete_session(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let id = req.param("id").unwrap_or("");
    if !model::valid_id(id) {
        return Response::error(404, "no such session");
    }
    match Lock::with(STORE_LOCK, || {
        let Some(owned) = read_session(id) else {
            return Response::error(404, "no such session");
        };
        if owned.owner != who {
            return Response::error(404, "no such session");
        }
        if let Err(why) = Fs::remove_if_present(&path(&session_file(id))) {
            return busy(&why.to_string());
        }
        if let Err(why) = Fs::remove_if_present(&path(&messages_file(id))) {
            return busy(&why.to_string());
        }
        let mut ids = index_of(&who);
        ids.retain(|other| other != id);
        match write_json(&index_file(&who), &ids) {
            Ok(()) => Response::ok(&json!({ "ok": true })),
            Err(why) => busy(&why),
        }
    }) {
        Ok(r) => r,
        Err(e) => busy(&format!("the anchor store is busy: {e}")),
    }
}

fn show_session(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    let id = req.param("id").unwrap_or("");
    let Some(owned) = read_session(id) else {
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

/// Drop the message a refused turn saved, so a retry does not double it.
fn remove_message(session_id: &str, message_id: &str) -> Result<(), String> {
    guarded(|| {
        let mut list = read_messages(session_id);
        list.retain(|m| m.id != message_id);
        write_messages(session_id, &list)
    })
}

fn post_message(req: &Request) -> Response {
    let Some(who) = owner(&req.caller) else {
        return Response::error(403, "sign in first");
    };
    if base_url().is_none() {
        return Response::error(404, "this box runs no language model");
    }
    let id = req.param("id").unwrap_or("");
    let Some(owned) = read_session(id) else {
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
        at: Clock::now(),
    };
    let turn_id = new_id();
    let kept = Kept {
        owner: who,
        turn: Turn {
            id: turn_id.clone(),
            session: id.to_string(),
            agent: agent.agent.slug.clone(),
            state: "queued".into(),
            reply: String::new(),
            tool: None,
            error: None,
        },
    };
    if let Err(why) = guarded(|| append_message_locked(id, &message)) {
        return busy(&why);
    }
    Cache::set_json(&turn_key(&turn_id), &kept, TURN_SECS);
    let input = serde_json::to_vec(&json!({ "turn": turn_id })).unwrap_or_default();
    if let Err(e) = Jobs::spawn("turn", &input) {
        losos_plugin::Log::info(&format!("a turn waits: {e}"));
        // The job never ran: undo the message and the turn it would answer.
        Cache::remove(&turn_key(&turn_id));
        let _ = remove_message(id, &message.id);
        return Response::json(
            429,
            &json!({ "error": "the box's AI is answering another turn", "busy": true }),
        );
    }
    Response::json(202, &serde_json::to_value(&kept.turn).unwrap_or_default())
}

fn append_message_locked(session_id: &str, message: &Message) -> Result<(), String> {
    let mut list = read_messages(session_id);
    list.push(message.clone());
    let start = list.len().saturating_sub(MAX_SESSION_MESSAGES);
    write_messages(session_id, &list[start..])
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
    Cache::set(&stop_key(&kept.turn.id), b"1", TURN_SECS);
    if kept.turn.state == "queued" || kept.turn.state == "running" {
        kept.turn.state = "stopped".into();
        Cache::set_json(&turn_key(&kept.turn.id), &kept, TURN_SECS);
    }
    Response::ok(&serde_json::to_value(&kept.turn).unwrap_or_default())
}

// ── The turn's loop ──────────────────────────────────────────────────────

/// One round of the model's answer, asked again after a tool, inside the
/// turn's one deadline: three rounds of the full job timeout would
/// overrun the host's hard limit and leave the page polling forever.
/// The answer is read as it arrives, so a Stop ends the call instead of
/// waiting for the model and holding the box's one job slot.
fn ask_model(messages: &[Value], deadline: u64, turn_id: &str) -> Result<String, String> {
    let url = base_url().ok_or("this box runs no language model")?;
    let left = deadline.saturating_sub(Clock::monotonic_ms());
    if left < 10_000 {
        return Err("the turn ran out of time".into());
    }
    let answer = http::Request::post(&format!("{url}/api/chat"))
        .json(&model::chat_body(&model_name(), context(), messages))
        // The rest of the turn's budget, less a margin to save the failure.
        .timeout_ms(left.saturating_sub(5_000).min(u32::MAX as u64) as u32)
        .send()
        .map_err(|e| format!("the model did not answer: {e}"))?;
    if !(200..300).contains(&answer.status) {
        return Err(format!("the model answered {}", answer.status));
    }
    let mut body = Vec::new();
    loop {
        if stopped(turn_id) {
            // Dropping the streamed body ends the request: the person's Stop
            // must not wait for a slow model or keep the job slot.
            return Err("the turn was stopped".into());
        }
        match answer
            .read(64 * 1024)
            .map_err(|e| format!("the model did not answer: {e}"))?
        {
            Some(chunk) => {
                body.extend_from_slice(&chunk);
                if body.len() > 1024 * 1024 {
                    return Err("the model's answer was too long".into());
                }
            }
            None => break,
        }
    }
    let v = serde_json::from_slice::<Value>(&body)
        .map_err(|_| "the model's answer was not JSON".to_string())?;
    model::answer_of(&v).ok_or_else(|| "the model's answer had no text".into())
}

/// A tool the turn used, run on the box: the time, the roster, or one
/// message to another session of the same person's the agent belongs to.
fn run_tool(
    agent: &Agent,
    owner: &str,
    name: &str,
    args: &Value,
    here: &str,
    turn_id: &str,
) -> Result<String, String> {
    match name {
        "now" => Ok(iso_now()),
        "list_agents" => {
            let list: Vec<Agent> = agents().into_iter().map(|a| a.agent).collect();
            Ok(serde_json::to_string(&list).unwrap_or_default())
        }
        "send_message" => {
            let target = args["session"].as_str().unwrap_or("").trim().to_string();
            let text = model::clean(args["text"].as_str().unwrap_or(""));
            if !model::valid_id(&target) {
                return Err("send_message needs a session id".into());
            }
            if target == here {
                return Err("send_message sends to another session".into());
            }
            let Some(other) = read_session(&target) else {
                return Err("no such session".into());
            };
            // The agent's slug is shared, so membership says nothing about
            // whose session this is; only the turn's owner may write here.
            if other.owner != owner {
                return Err("no such session".into());
            }
            if !other.session.members.contains(&agent.slug) {
                return Err("the agent is not a member of that session".into());
            }
            if text.is_empty() {
                return Err("send_message needs a text".into());
            }
            // A Stop can land while the tool round runs: write nothing after it.
            if stopped(turn_id) {
                return Err("the turn was stopped".into());
            }
            append_message(
                &target,
                &Message {
                    id: new_id(),
                    kind: "agent".into(),
                    author: agent.display.clone(),
                    text,
                    at: Clock::now(),
                },
            )?;
            Ok("sent".into())
        }
        _ => Err("no such tool".into()),
    }
}

/// The box's time, as far as the plugin sees it: seconds since the epoch,
/// so the model never invents a date. The monotonic clock is uptime, not
/// the time of day.
fn iso_now() -> String {
    format!("unix {}", Clock::now())
}

fn env_flag(name: &str) -> Option<bool> {
    match Config::get_or(name, "").trim() {
        "1" | "true" | "yes" => Some(true),
        "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn assistant_ok() -> bool {
    env_flag("disable") != Some(true) && env_flag("assistant") != Some(false)
}

pub struct AnchorPlugin;

impl Plugin for AnchorPlugin {
    fn handle(req: Request) -> Response {
        if !assistant_ok() && req.method != "GET" {
            return Response::error(
                403,
                "Anchor bots are experimental and off. Turn on Ask AI outside LosOS Office under Settings → AI.",
            );
        }
        match (req.method.as_str(), req.route.as_str()) {
            ("GET", "/api/anchor/agents") => list_agents(),
            ("POST", "/api/anchor/agents") => put_agent(&req),
            ("DELETE", "/api/anchor/agents/{slug}") => delete_agent(&req),
            ("GET", "/api/anchor/sessions") => list_sessions(&req),
            ("POST", "/api/anchor/sessions") => open_session(&req),
            ("GET", "/api/anchor/sessions/{id}") => show_session(&req),
            ("DELETE", "/api/anchor/sessions/{id}") => delete_session(&req),
            ("POST", "/api/anchor/sessions/{id}/messages") => post_message(&req),
            ("GET", "/api/anchor/sessions/{id}/turns/{turn}") => show_turn(&req),
            ("DELETE", "/api/anchor/sessions/{id}/turns/{turn}") => stop_turn(&req),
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
        let Some(mut kept) = Cache::get_json::<Kept>(&turn_key(&turn_id)) else {
            return;
        };
        match run_turn(&mut kept) {
            Ok(()) => {}
            Err(why) => {
                if stopped(&turn_id) {
                    // A stopped turn is not a failure; the stop flag wins.
                    kept.turn.state = "stopped".into();
                    kept.turn.error = None;
                } else {
                    losos_plugin::Log::warn(&format!("a turn failed: {why}"));
                    kept.turn.state = "failed".into();
                    kept.turn.error = Some(why);
                }
            }
        }
        if stopped(&turn_id) {
            kept.turn.state = "stopped".into();
        }
        Cache::set_json(&turn_key(&turn_id), &kept, TURN_SECS);
    }
}

/// The loop: read the history, ask the model, use one tool if it asked,
/// and the last words land in the session as the agent's message.
fn run_turn(kept: &mut Kept) -> Result<(), String> {
    let (session_id, slug) = (kept.turn.session.clone(), kept.turn.agent.clone());
    let agent = agent_of(&slug).ok_or("the agent left the roster")?.agent;
    kept.turn.state = "running".into();
    Cache::set_json(&turn_key(&kept.turn.id), kept, TURN_SECS);
    let deadline = Clock::monotonic_ms().saturating_add(TURN_BUDGET_MS);
    let mut messages = model::build_messages(&agent, &read_messages(&session_id));
    for _ in 0..model::MAX_TOOL_ROUNDS {
        if stopped(&kept.turn.id) {
            return Ok(());
        }
        let reply = ask_model(&messages, deadline, &kept.turn.id)?;
        // Stop during the model call: the answer must not use a tool or
        // land in the chat after the person pressed Stop.
        if stopped(&kept.turn.id) {
            return Ok(());
        }
        match model::parse_tool(&reply) {
            Some((name, args)) => {
                kept.turn.tool = Some(name.clone());
                Cache::set_json(&turn_key(&kept.turn.id), kept, TURN_SECS);
                let result = run_tool(
                    &agent,
                    &kept.owner,
                    &name,
                    &args,
                    &session_id,
                    &kept.turn.id,
                )?;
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
                        at: Clock::now(),
                    },
                )?;
                return Ok(());
            }
        }
    }
    Err("the turn used its tools and still did not answer".into())
}

losos_plugin::export!(AnchorPlugin);
