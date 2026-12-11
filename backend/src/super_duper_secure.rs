//! Super duper secure messaging mode: one simplex-chat SimpleX CLI per
//! LosOS box, one SimpleX user profile per LosOS person.
//!
//! Opt-in beside LosOS Chat's Matrix flow, never touching it. Every
//! operation is serialised on one mutex, because simplex-chat has one
//! active user at a time; per operation the bridge first makes sure the
//! person's SimpleX user exists (a person->userId map kept in
//! `LOSOS_SUPER_DUPER_SECURE_USERS_FILE`, written atomically, mode
//! 0600), switches to it with `/_user`, and then runs its command on
//! the person's own conversations only. What SimpleX guarantees: no
//! user identifiers, contacts added only by one-time invitation passed
//! out of band, end-to-end encryption with the double ratchet (with
//! post-quantum KEM) so relay servers cannot read messages, private
//! message routing always, the database encrypted at rest. Messages
//! never touch Synapse/Matrix, never leave the box except encrypted to
//! SimpleX relays, and nothing here logs message text, links or names;
//! errors carry type strings only.
//!
//! Transport is one request/response per command over a WebSocket
//! (`{"corrId","cmd"}` out, `{"corrId","resp"}` back); frames whose
//! corrId is not ours are events and are skipped. Behind [`Transport`]
//! so tests need no server; [`WsTransport`] speaks to simplex-chat on
//! loopback only. [`from_env`] reads `LOSOS_SUPER_DUPER_SECURE_API`
//! (`127.0.0.1:port`, must be loopback) and
//! `LOSOS_SUPER_DUPER_SECURE_USERS_FILE`, and is `None` when the mode
//! is off.

use std::collections::BTreeMap;
use std::fmt;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite;

/// One command in, the `resp` object of the answer out; `chatCmdError`
/// responses are `Ok(resp)` and mapped by the caller. `Err` is a
/// transport or answer-shape failure; payloads name types, never
/// message text or links.
pub trait Transport: Send + Sync {
    fn call(&self, cmd: &str) -> Result<Value, Error>;
}

/// Why a super duper secure messaging operation could not happen.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The request itself was refused; the reason names the rule
    /// broken, never what was sent.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// SimpleX answered `chatCmdError`; `0` is the error type string
    /// only, never message text.
    #[error("SimpleX refused: {0}")]
    ChatCmdError(String),
    /// SimpleX could not be reached or answered something unusable;
    /// `0` names an error type only.
    #[error("SimpleX error: {0}")]
    SimpleX(String),
    /// The address simplex-chat listens on is not loopback.
    #[error("SimpleX API address is not loopback")]
    NotLoopback,
    /// The person->userId users file could not be read or written.
    #[error("could not read or write the SimpleX users file")]
    Storage,
}

/// A SimpleX contact of one person's profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Contact {
    /// SimpleX `contactId`, scoped to the person's own profile.
    pub id: i64,
    /// The name the contact is shown as.
    pub name: String,
    /// Whether the connection is `ready`.
    pub ready: bool,
}

/// Which SimpleX conversation a chat operation targets; rendered as
/// `@<id>` for a contact, `#<id>` for a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRef {
    /// A one-to-one conversation with a contact.
    Contact(i64),
    /// A group conversation.
    Group(i64),
}

impl ChatRef {
    /// The conversation id, scoped to the person's own profile.
    #[must_use]
    pub fn id(self) -> i64 {
        match self {
            ChatRef::Contact(id) | ChatRef::Group(id) => id,
        }
    }

    /// `"contact"` or `"group"`.
    #[must_use]
    pub fn kind(self) -> &'static str {
        match self {
            ChatRef::Contact(_) => "contact",
            ChatRef::Group(_) => "group",
        }
    }

    /// `@<id>` / `#<id>`, the SimpleX command form.
    #[must_use]
    pub fn render(self) -> String {
        match self {
            ChatRef::Contact(id) => format!("@{id}"),
            ChatRef::Group(id) => format!("#{id}"),
        }
    }

    /// Build a [`ChatRef`] from `kind` (`"contact"`|`"group"`) and id.
    pub fn from_kind(kind: &str, id: i64) -> Result<ChatRef, Error> {
        match kind {
            "contact" => Ok(ChatRef::Contact(id)),
            "group" => Ok(ChatRef::Group(id)),
            _ => Err(Error::Invalid(
                "kind must be \"contact\" or \"group\"".into(),
            )),
        }
    }
}

impl fmt::Display for ChatRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

/// One conversation in a person's profile: a contact or a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Chat {
    /// `"contact"` or `"group"`.
    pub kind: String,
    /// SimpleX `contactId` / `groupId`, scoped to the profile.
    pub id: i64,
    /// The contact or group name shown.
    pub name: String,
    /// Whether the conversation can be used (connection `ready`, or
    /// group membership active).
    pub ready: bool,
}

/// One text message in a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Message {
    /// SimpleX `itemId`.
    pub id: i64,
    /// `itemTs`.
    pub at: String,
    /// Whether this person sent it (`directSnd`/`groupSnd`), not
    /// received it (`directRcv`/`groupRcv`).
    pub mine: bool,
    /// The sender's display name; empty for messages this person sent.
    pub from: String,
    /// The message text.
    pub text: String,
}

/// Longest invitation link accepted, in characters.
const MAX_LINK_CHARS: usize = 2048;
/// Longest message accepted, in characters.
const MAX_TEXT_CHARS: usize = 16000;
/// How many recent items `/_get chat` asks for.
const MESSAGES_COUNT: i64 = 100;
/// Read/write/connect timeout on the WebSocket's TcpStream.
const WS_TIMEOUT: Duration = Duration::from_secs(30);

/// What every chat operation on one person's own profile does.
pub struct Bridge<T: Transport> {
    transport: T,
    users_file: PathBuf,
    /// Serialises every operation; simplex-chat has one active user.
    lock: Mutex<()>,
}

impl<T: Transport> Bridge<T> {
    #[must_use]
    pub fn new(transport: T, users_file: PathBuf) -> Bridge<T> {
        Bridge {
            transport,
            users_file,
            lock: Mutex::new(()),
        }
    }

    /// The person's contacts in their own SimpleX profile.
    pub fn contacts(&self, person: &str, shown_name: &str) -> Result<Vec<Contact>, Error> {
        let _guard = lock(&self.lock);
        let user_id = self.active_user(person, shown_name)?;
        let resp = self.user_cmd(user_id, &format!("/_contacts {user_id}"), &["contactsList"])?;
        parse_contacts(&resp)
    }

    /// The person's contacts and groups in their own SimpleX profile.
    pub fn chats(&self, person: &str, shown_name: &str) -> Result<Vec<Chat>, Error> {
        let _guard = lock(&self.lock);
        let user_id = self.active_user(person, shown_name)?;
        let contacts_resp =
            self.user_cmd(user_id, &format!("/_contacts {user_id}"), &["contactsList"])?;
        let groups_resp =
            self.user_cmd(user_id, &format!("/_groups {user_id}"), &["groupsList"])?;
        let mut chats = parse_contacts(&contacts_resp)?
            .into_iter()
            .map(|c| Chat {
                kind: "contact".into(),
                id: c.id,
                name: c.name,
                ready: c.ready,
            })
            .collect::<Vec<_>>();
        chats.extend(parse_groups(&groups_resp)?);
        Ok(chats)
    }

    /// Create a group named `name` in the person's profile; returns
    /// its id and a group link members can join with (`member` role).
    /// `name` is checked first: 1..=64 characters, no control
    /// characters. The profile sent to SimpleX is JSON-escaped.
    pub fn create_group(
        &self,
        person: &str,
        shown_name: &str,
        name: &str,
    ) -> Result<(i64, String), Error> {
        check_group_name(name)?;
        let _guard = lock(&self.lock);
        let user_id = self.active_user(person, shown_name)?;
        let payload = serde_json::to_string(&json!({
            "displayName": name,
            "fullName": "",
        }))
        .map_err(|_| Error::SimpleX("json".into()))?;
        let created = self.user_cmd(
            user_id,
            &format!("/_group {user_id} {payload}"),
            &["groupCreated"],
        )?;
        let group_id = created
            .get("groupInfo")
            .and_then(|g| g.get("groupId"))
            .and_then(Value::as_i64)
            .ok_or_else(|| Error::SimpleX("no group id in answer".into()))?;
        let linked = self.user_cmd(
            user_id,
            &format!("/_create link #{group_id} member"),
            &["groupLinkCreated"],
        )?;
        let conn = linked
            .get("groupLink")
            .and_then(|l| l.get("connLinkContact"))
            .ok_or_else(|| Error::SimpleX("no group link in answer".into()))?;
        let link = conn
            .get("connShortLink")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                conn.get("connFullLink")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
            })
            .ok_or_else(|| Error::SimpleX("no group link in answer".into()))?;
        Ok((group_id, link.to_string()))
    }

    /// A fresh one-time invitation link for the person; anyone given it
    /// can connect once. `connShortLink`, or `connFullLink` when there
    /// is no short link.
    pub fn invite(&self, person: &str, shown_name: &str) -> Result<String, Error> {
        let _guard = lock(&self.lock);
        let user_id = self.active_user(person, shown_name)?;
        let resp = self.user_cmd(user_id, &format!("/_connect {user_id}"), &["invitation"])?;
        let conn = resp
            .get("connLinkInvitation")
            .ok_or_else(|| Error::SimpleX("no invitation link".into()))?;
        let link = conn
            .get("connShortLink")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                conn.get("connFullLink")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
            })
            .ok_or_else(|| Error::SimpleX("no invitation link".into()))?;
        Ok(link.to_string())
    }

    /// Connect the person's profile to `link`: a one-time invitation,
    /// contact address or group link. `link` is checked before any
    /// command is sent.
    pub fn connect(&self, person: &str, shown_name: &str, link: &str) -> Result<(), Error> {
        check_link(link)?;
        let _guard = lock(&self.lock);
        let user_id = self.active_user(person, shown_name)?;
        self.user_cmd(
            user_id,
            &format!("/connect {link}"),
            &["sentConfirmation", "contactAlreadyExists", "sentInvitation"],
        )?;
        Ok(())
    }

    /// Text messages in `chat`; with `after`, only items after that
    /// `itemId`. Only conversations in the person's own profile are
    /// reachable. Group messages carry the sender's display name in
    /// `from`; messages this person sent have `from` empty.
    pub fn messages(
        &self,
        person: &str,
        shown_name: &str,
        chat: ChatRef,
        after: Option<i64>,
    ) -> Result<Vec<Message>, Error> {
        check_chat_ref(chat)?;
        if after.is_some_and(|a| a < 0) {
            return Err(Error::Invalid("after must not be negative".into()));
        }
        let _guard = lock(&self.lock);
        let user_id = self.active_user(person, shown_name)?;
        let pagination = match after {
            Some(after) => format!("after={after} count={MESSAGES_COUNT}"),
            None => format!("count={MESSAGES_COUNT}"),
        };
        let rendered = chat.render();
        let resp = self.user_cmd(
            user_id,
            &format!("/_get chat {rendered} {pagination}"),
            &["apiChat"],
        )?;
        let chat_resp = resp
            .get("chat")
            .ok_or_else(|| Error::SimpleX("no chat in answer".into()))?;
        let items = chat_resp
            .get("chatItems")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::SimpleX("no chat items in answer".into()))?;
        let mut messages: Vec<Message> = items.iter().filter_map(parse_message).collect();
        if matches!(chat, ChatRef::Contact(_)) {
            let contact_name = contact_display_name(chat_resp);
            if !contact_name.is_empty() {
                for m in &mut messages {
                    if !m.mine && m.from.is_empty() {
                        m.from.clone_from(&contact_name);
                    }
                }
            }
        }
        Ok(messages)
    }

    /// Send `text` to `chat`, returning the message as sent. `text` is
    /// checked before any command is sent: not empty, at most 16000
    /// characters, no NUL.
    pub fn send(
        &self,
        person: &str,
        shown_name: &str,
        chat: ChatRef,
        text: &str,
    ) -> Result<Message, Error> {
        check_chat_ref(chat)?;
        check_text(text)?;
        let _guard = lock(&self.lock);
        let user_id = self.active_user(person, shown_name)?;
        let payload = serde_json::to_string(&json!([{
            "msgContent": { "type": "text", "text": text },
        }]))
        .map_err(|_| Error::SimpleX("json".into()))?;
        let rendered = chat.render();
        let resp = self.user_cmd(
            user_id,
            &format!("/_send {rendered} json {payload}"),
            &["newChatItems"],
        )?;
        let chat_items = resp
            .get("chatItems")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::SimpleX("no chat items in answer".into()))?;
        chat_items
            .iter()
            .find_map(parse_achat_item)
            .ok_or_else(|| Error::SimpleX("no message in answer".into()))
    }

    /// Under `lock`. The person's SimpleX user id (the user is made
    /// first if the map has none; the profile's display name is
    /// `shown_name`, JSON-escaped); the caller then runs per-user
    /// commands, each preceded by `/_user`.
    fn active_user(&self, person: &str, shown_name: &str) -> Result<i64, Error> {
        if person.is_empty() {
            return Err(Error::Invalid("person must not be empty".into()));
        }
        let mut users = read_users(&self.users_file)?;
        match users.get(person).copied() {
            Some(user_id) => Ok(user_id),
            None => {
                let payload = serde_json::to_string(&json!({
                    "profile": { "displayName": shown_name, "fullName": "" },
                    "pastTimestamp": false,
                }))
                .map_err(|_| Error::SimpleX("json".into()))?;
                let resp = check_resp(
                    self.transport.call(&format!("/_create user {payload}"))?,
                    &["activeUser"],
                )?;
                let user_id = resp
                    .get("user")
                    .and_then(|u| u.get("userId"))
                    .and_then(Value::as_i64)
                    .ok_or_else(|| Error::SimpleX("no user id in answer".into()))?;
                users.insert(person.to_string(), user_id);
                save_users(&self.users_file, &users)?;
                Ok(user_id)
            }
        }
    }

    /// `/_user <user_id>`, then `cmd`, answer checked against `wanted`.
    fn user_cmd(&self, user_id: i64, cmd: &str, wanted: &[&str]) -> Result<Value, Error> {
        check_resp(
            self.transport.call(&format!("/_user {user_id}"))?,
            &["activeUser"],
        )?;
        check_resp(self.transport.call(cmd)?, wanted)
    }
}

/// SimpleX chat commands. `addr` is `host:port` (or `ws://host:port`)
/// on loopback; anything else is refused. One WebSocket per operation,
/// reads skipping every frame whose `corrId` is not ours (events carry
/// no `corrId`); reads time out. No message text or links are logged.
pub struct WsTransport {
    pub addr: String,
}

impl Transport for WsTransport {
    fn call(&self, cmd: &str) -> Result<Value, Error> {
        let sock = parse_loopback(&self.addr).ok_or(Error::NotLoopback)?;
        let stream = TcpStream::connect_timeout(&sock, WS_TIMEOUT).map_err(io_error)?;
        stream
            .set_read_timeout(Some(WS_TIMEOUT))
            .map_err(io_error)?;
        stream
            .set_write_timeout(Some(WS_TIMEOUT))
            .map_err(io_error)?;
        let url = format!("ws://{sock}");
        let (mut ws, _response) = tungstenite::client::client(url.as_str(), stream)
            .map_err(|_| Error::SimpleX("handshake".into()))?;

        static CORR_IDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let corr_id = format!(
            "losos-{}-{}",
            std::process::id(),
            CORR_IDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let request = json!({ "corrId": corr_id, "cmd": cmd });
        let text = serde_json::to_string(&request).map_err(|_| Error::SimpleX("json".into()))?;
        ws.send(tungstenite::Message::text(text))
            .map_err(ws_error)?;

        loop {
            match ws.read().map_err(ws_error)? {
                tungstenite::Message::Text(text) => {
                    let Ok(frame) = serde_json::from_str::<Value>(text.as_str()) else {
                        return Err(Error::SimpleX("invalid frame".into()));
                    };
                    if frame.get("corrId").and_then(Value::as_str) != Some(corr_id.as_str()) {
                        continue;
                    }
                    let resp = frame
                        .get("resp")
                        .cloned()
                        .ok_or_else(|| Error::SimpleX("no resp in answer".into()))?;
                    let _ = ws.close(None);
                    return Ok(resp);
                }
                tungstenite::Message::Close(_) => return Err(Error::SimpleX("closed".into())),
                _ => {}
            }
        }
    }
}

/// `host:port` (or `ws://host:port`) to a loopback socket address;
/// `None` for anything else, in particular any address not on
/// loopback.
fn parse_loopback(addr: &str) -> Option<SocketAddr> {
    let trimmed = addr.trim();
    let authority = trimmed.strip_prefix("ws://").unwrap_or(trimmed);
    let sock: SocketAddr = authority.parse().ok()?;
    if sock.ip().is_loopback() {
        Some(sock)
    } else {
        None
    }
}

fn io_error(e: std::io::Error) -> Error {
    let kind = match e.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => "timeout",
        _ => "io",
    };
    Error::SimpleX(kind.into())
}

fn ws_error(e: tungstenite::Error) -> Error {
    let error_type = match e {
        tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed => "closed",
        tungstenite::Error::Io(io)
            if matches!(
                io.kind(),
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ) =>
        {
            "timeout"
        }
        tungstenite::Error::Io(_) => "io",
        tungstenite::Error::Tls(_) => "tls",
        tungstenite::Error::Capacity(_) => "capacity",
        tungstenite::Error::Protocol(_) => "protocol",
        tungstenite::Error::WriteBufferFull(_) => "write-buffer-full",
        tungstenite::Error::Utf8(_) => "utf8",
        tungstenite::Error::AttackAttempt => "attack",
        tungstenite::Error::Url(_) => "url",
        _ => "error",
    };
    Error::SimpleX(error_type.into())
}

/// The environment `modules/super-duper-secure-messaging.nix` sets
/// when the mode is on; `None` when it is off. `LOSOS_SUPER_DUPER_
/// SECURE_API` must name loopback, or it is refused with a warning.
#[must_use]
pub fn from_env() -> Option<Bridge<WsTransport>> {
    let addr = match std::env::var("LOSOS_SUPER_DUPER_SECURE_API") {
        Ok(addr) if !addr.trim().is_empty() => addr.trim().to_string(),
        _ => return None,
    };
    if parse_loopback(&addr).is_none() {
        tracing::warn!(
            "LOSOS_SUPER_DUPER_SECURE_API is not loopback; super duper secure messaging is off"
        );
        return None;
    }
    let users_file = match std::env::var_os("LOSOS_SUPER_DUPER_SECURE_USERS_FILE") {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => {
            tracing::warn!("LOSOS_SUPER_DUPER_SECURE_USERS_FILE is not set; super duper secure messaging is off");
            return None;
        }
    };
    Some(Bridge::new(WsTransport { addr }, users_file))
}

fn check_chat_ref(chat: ChatRef) -> Result<(), Error> {
    if chat.id() < 0 {
        return Err(Error::Invalid("chat id must not be negative".into()));
    }
    Ok(())
}

/// Longest group name accepted, in characters.
const MAX_GROUP_NAME_CHARS: usize = 64;

fn check_group_name(name: &str) -> Result<(), Error> {
    if name.is_empty() {
        return Err(Error::Invalid("group name must not be empty".into()));
    }
    if name.chars().count() > MAX_GROUP_NAME_CHARS {
        return Err(Error::Invalid(format!(
            "group name must be at most {MAX_GROUP_NAME_CHARS} characters"
        )));
    }
    if name.chars().any(char::is_control) {
        return Err(Error::Invalid(
            "group name must not contain control characters".into(),
        ));
    }
    Ok(())
}

fn check_text(text: &str) -> Result<(), Error> {
    if text.is_empty() {
        return Err(Error::Invalid("text must not be empty".into()));
    }
    if text.chars().count() > MAX_TEXT_CHARS {
        return Err(Error::Invalid(format!(
            "text must be at most {MAX_TEXT_CHARS} characters"
        )));
    }
    if text.contains('\0') {
        return Err(Error::Invalid("text must not contain NUL".into()));
    }
    Ok(())
}

fn check_link(link: &str) -> Result<(), Error> {
    if valid_link(link) {
        Ok(())
    } else {
        Err(Error::Invalid(
            "link must be a SimpleX invitation, address or group link (https://<host>/i#..., \
             https://<host>/a#..., https://<host>/c#..., https://<host>/g#..., or simplex:/...), \
             no whitespace, at most 2048 characters"
                .into(),
        ))
    }
}

fn valid_link(link: &str) -> bool {
    if link.is_empty() || link.chars().count() > MAX_LINK_CHARS {
        return false;
    }
    if link.chars().any(|c| c.is_whitespace() || c == '\0') {
        return false;
    }
    if let Some(rest) = link.strip_prefix("https://") {
        let Some((host, path)) = rest.split_once('/') else {
            return false;
        };
        if host.is_empty()
            || host.contains('@')
            || host.contains('#')
            || host.contains('?')
            || host.contains('\\')
        {
            return false;
        }
        let mut chars = path.chars();
        let Some(kind) = chars.next() else {
            return false;
        };
        if !matches!(kind, 'i' | 'a' | 'c' | 'g') {
            return false;
        }
        if chars.next() != Some('#') {
            return false;
        }
        if chars.next().is_none() {
            return false;
        }
        true
    } else if let Some(rest) = link.strip_prefix("simplex:/") {
        !rest.is_empty() && !rest.starts_with('/')
    } else {
        false
    }
}

fn check_resp(resp: Value, wanted: &[&str]) -> Result<Value, Error> {
    let actual = resp
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();
    if actual == "chatCmdError" {
        let error_type = chat_cmd_error_type(&resp);
        tracing::warn!(error_type = %error_type, "super duper secure messaging: SimpleX refused");
        return Err(Error::ChatCmdError(error_type));
    }
    if wanted.contains(&actual.as_str()) {
        return Ok(resp);
    }
    tracing::warn!(error_type = %actual, "super duper secure messaging: unexpected answer");
    Err(Error::SimpleX(actual))
}

fn chat_cmd_error_type(resp: &Value) -> String {
    let chat_error = resp.get("chatError");
    if let Some(error_type) = chat_error
        .and_then(|c| c.get("errorType"))
        .and_then(|e| e.get("type"))
        .and_then(Value::as_str)
    {
        return error_type.to_string();
    }
    if let Some(error_type) = chat_error
        .and_then(|c| c.get("type"))
        .and_then(Value::as_str)
    {
        return error_type.to_string();
    }
    "unknown".into()
}

fn parse_contacts(resp: &Value) -> Result<Vec<Contact>, Error> {
    let contacts = resp
        .get("contacts")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::SimpleX("no contacts in answer".into()))?;
    let mut out = Vec::new();
    for c in contacts {
        let Some(id) = c.get("contactId").and_then(Value::as_i64) else {
            continue;
        };
        let name = c
            .get("localDisplayName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let ready = c
            .get("activeConn")
            .and_then(|conn| conn.get("connStatus"))
            .and_then(|status| status.get("type"))
            .and_then(Value::as_str)
            == Some("ready");
        out.push(Contact { id, name, ready });
    }
    Ok(out)
}

/// `membership.memberStatus` values that mean the person is in the
/// group and can read/send; anything else (invited, accepted,
/// announced, left, removed, ...) is not ready.
const GROUP_ACTIVE_MEMBER_STATUSES: &[&str] = &["connected", "complete", "creator"];

fn parse_groups(resp: &Value) -> Result<Vec<Chat>, Error> {
    let groups = resp
        .get("groups")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::SimpleX("no groups in answer".into()))?;
    let mut out = Vec::new();
    for g in groups {
        let Some(id) = g.get("groupId").and_then(Value::as_i64) else {
            continue;
        };
        let name = g
            .get("groupProfile")
            .and_then(|p| p.get("displayName"))
            .and_then(Value::as_str)
            .or_else(|| g.get("localDisplayName").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();
        let member_status = g
            .get("membership")
            .and_then(|m| m.get("memberStatus"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let ready = GROUP_ACTIVE_MEMBER_STATUSES.contains(&member_status);
        out.push(Chat {
            kind: "group".into(),
            id,
            name,
            ready,
        });
    }
    Ok(out)
}

fn parse_message(item: &Value) -> Option<Message> {
    let chat_dir_obj = item.get("chatDir")?;
    let chat_dir = chat_dir_obj.get("type")?.as_str()?;
    let mine = match chat_dir {
        "directSnd" | "groupSnd" => true,
        "directRcv" | "groupRcv" => false,
        _ => return None,
    };
    let content = item.get("content")?;
    let content_type = content.get("type").and_then(Value::as_str)?;
    if content_type != "sndMsgContent" && content_type != "rcvMsgContent" {
        return None;
    }
    let msg_content = content.get("msgContent")?;
    if msg_content.get("type").and_then(Value::as_str) != Some("text") {
        return None;
    }
    let meta = item.get("meta")?;
    let id = meta.get("itemId")?.as_i64()?;
    let at = meta.get("itemTs")?.as_str()?.to_string();
    let text = msg_content
        .get("text")
        .and_then(Value::as_str)
        .or_else(|| meta.get("itemText").and_then(Value::as_str))?
        .to_string();
    let from = if mine {
        String::new()
    } else if chat_dir == "groupRcv" {
        chat_dir_obj
            .get("groupMember")
            .map(group_member_name)
            .unwrap_or_default()
    } else {
        String::new()
    };
    Some(Message {
        id,
        at,
        mine,
        from,
        text,
    })
}

/// The contact's display name in a direct chat: `localDisplayName`,
/// else `profile.displayName`, else empty.
fn contact_display_name(chat_resp: &Value) -> String {
    let Some(contact) = chat_resp.get("chatInfo").and_then(|i| i.get("contact")) else {
        return String::new();
    };
    contact
        .get("localDisplayName")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            contact
                .get("profile")
                .and_then(|p| p.get("displayName"))
                .and_then(Value::as_str)
        })
        .unwrap_or("")
        .to_string()
}

/// The sender's display name: `memberProfile.displayName`, or
/// `localDisplayName`, or empty when neither is present.
fn group_member_name(member: &Value) -> String {
    member
        .get("memberProfile")
        .and_then(|p| p.get("displayName"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| member.get("localDisplayName").and_then(Value::as_str))
        .unwrap_or("")
        .to_string()
}

fn parse_achat_item(item: &Value) -> Option<Message> {
    parse_message(item.get("chatItem")?)
}

fn read_users(path: &Path) -> Result<BTreeMap<String, i64>, Error> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(_) => return Err(Error::Storage),
    };
    if text.trim().is_empty() {
        return Ok(BTreeMap::new());
    }
    serde_json::from_str::<BTreeMap<String, i64>>(&text).map_err(|_| Error::Storage)
}

fn save_users(path: &Path, users: &BTreeMap<String, i64>) -> Result<(), Error> {
    let content = serde_json::to_vec(users).map_err(|_| Error::Storage)?;
    crate::io_backend::atomic_write_secret(path, &content).map_err(|_| Error::Storage)
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::Arc;

    const INVITATION: &str = include_str!("../tests/fixtures/simplex/invitation.json");
    const CONTACTS_LIST: &str = include_str!("../tests/fixtures/simplex/contactsList.json");
    const API_CHAT: &str = include_str!("../tests/fixtures/simplex/apiChat.json");
    const SENT_CONFIRMATION: &str = include_str!("../tests/fixtures/simplex/sentConfirmation.json");
    const NEW_CHAT_ITEMS_SENT: &str =
        include_str!("../tests/fixtures/simplex/newChatItems_sent.json");
    const GROUP_CREATED: &str = include_str!("../tests/fixtures/simplex/groupCreated.json");
    const GROUP_LINK_CREATED: &str =
        include_str!("../tests/fixtures/simplex/groupLinkCreated.json");
    const SENT_INVITATION_GROUP: &str =
        include_str!("../tests/fixtures/simplex/sentInvitation_group.json");
    const GROUPS_LIST: &str = include_str!("../tests/fixtures/simplex/groupsList.json");
    const NEW_CHAT_ITEMS_GROUP_SENT: &str =
        include_str!("../tests/fixtures/simplex/newChatItems_group_sent.json");
    const API_CHAT_GROUP: &str = include_str!("../tests/fixtures/simplex/apiChat_group.json");

    #[derive(Clone, Default)]
    struct MockTransport {
        commands: Arc<Mutex<Vec<String>>>,
        replies: Arc<Mutex<VecDeque<Value>>>,
    }

    impl MockTransport {
        fn new(replies: Vec<Value>) -> MockTransport {
            MockTransport {
                commands: Arc::new(Mutex::new(Vec::new())),
                replies: Arc::new(Mutex::new(replies.into_iter().collect())),
            }
        }

        fn recorded(&self) -> Vec<String> {
            lock(&self.commands).clone()
        }
    }

    impl Transport for MockTransport {
        fn call(&self, cmd: &str) -> Result<Value, Error> {
            lock(&self.commands).push(cmd.to_string());
            let mut replies = lock(&self.replies);
            match replies.pop_front() {
                Some(reply) => Ok(reply),
                None => Err(Error::SimpleX("no mock reply".into())),
            }
        }
    }

    fn fixture_resp(json: &str) -> Value {
        let doc: Value = serde_json::from_str(json).expect("fixture parses");
        doc.get("resp").cloned().expect("fixture has resp")
    }

    fn active_user(user_id: i64) -> Value {
        json!({ "type": "activeUser", "user": { "userId": user_id } })
    }

    fn active() -> Value {
        json!({ "type": "activeUser" })
    }

    fn chat_cmd_error(error_type: &str) -> Value {
        json!({
            "type": "chatCmdError",
            "chatError": {
                "type": "error",
                "errorType": { "type": error_type },
                "message": "SECRET MESSAGE TEXT",
                "displayName": "SECRET DISPLAY NAME",
            },
        })
    }

    fn users_file_with(dir: &tempfile::TempDir, map: &str) -> PathBuf {
        let path = dir.path().join("users.json");
        std::fs::write(&path, map).expect("write users file");
        path
    }

    #[test]
    fn profile_created_then_reused_from_the_users_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("users.json");

        let first = MockTransport::new(vec![active_user(4), active(), fixture_resp(CONTACTS_LIST)]);
        let bridge = Bridge::new(first.clone(), file.clone());
        let _ = bridge.contacts("alice", "Alice").unwrap();

        let create = format!(
            "/_create user {}",
            serde_json::to_string(&json!({
                "profile": { "displayName": "Alice", "fullName": "" },
                "pastTimestamp": false,
            }))
            .unwrap()
        );
        let commands = first.recorded();
        assert_eq!(commands.first(), Some(&create));
        assert_eq!(commands.get(1), Some(&"/_user 4".to_string()));
        assert_eq!(commands.get(2), Some(&"/_contacts 4".to_string()));

        let saved: BTreeMap<String, i64> =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(saved.get("alice"), Some(&4));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        let second = MockTransport::new(vec![active(), fixture_resp(CONTACTS_LIST)]);
        let bridge = Bridge::new(second.clone(), file.clone());
        let _ = bridge.contacts("alice", "Alice").unwrap();
        let commands = second.recorded();
        assert!(!commands.iter().any(|c| c.starts_with("/_create user")));
        assert_eq!(commands.first(), Some(&"/_user 4".to_string()));
    }

    #[test]
    fn display_name_is_json_escaped() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("users.json");
        let shown = "Alice \"The\" \n Bob\\";
        let transport =
            MockTransport::new(vec![active_user(2), active(), fixture_resp(CONTACTS_LIST)]);
        let bridge = Bridge::new(transport.clone(), file);
        let _ = bridge.contacts("alice", shown).unwrap();
        let create = transport
            .recorded()
            .into_iter()
            .find(|c| c.starts_with("/_create user "))
            .unwrap();
        let payload: Value =
            serde_json::from_str(create.trim_start_matches("/_create user ")).unwrap();
        assert_eq!(payload["profile"]["displayName"], shown);
        assert_eq!(payload["profile"]["fullName"], "");
        assert_eq!(payload["pastTimestamp"], false);
    }

    #[test]
    fn user_switched_before_every_per_user_command() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![
            active(),
            fixture_resp(CONTACTS_LIST),
            active(),
            fixture_resp(INVITATION),
            active(),
            fixture_resp(SENT_CONFIRMATION),
            active(),
            fixture_resp(API_CHAT),
            active(),
            fixture_resp(NEW_CHAT_ITEMS_SENT),
        ]);
        let bridge = Bridge::new(transport.clone(), file);

        let _ = bridge.contacts("alice", "Alice").unwrap();
        let _ = bridge.invite("alice", "Alice").unwrap();
        bridge
            .connect("alice", "Alice", "https://smp6.simplex.im/i#x")
            .unwrap();
        let _ = bridge
            .messages("alice", "Alice", ChatRef::Contact(3), None)
            .unwrap();
        let _ = bridge
            .send("alice", "Alice", ChatRef::Contact(3), "hello bob")
            .unwrap();

        let commands = transport.recorded();
        assert_eq!(commands.len(), 10, "{commands:?}");
        for pair in commands.chunks(2) {
            assert_eq!(pair[0], "/_user 3", "{commands:?}");
        }
        let per_user: Vec<&str> = commands.chunks(2).map(|pair| pair[1].as_str()).collect();
        assert_eq!(per_user[0], "/_contacts 3");
        assert_eq!(per_user[1], "/_connect 3");
        assert_eq!(per_user[2], "/connect https://smp6.simplex.im/i#x");
        assert_eq!(per_user[3], "/_get chat @3 count=100");
        assert!(per_user[4].starts_with("/_send @3 json "));
    }

    #[test]
    fn invite_returns_conn_short_link() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), fixture_resp(INVITATION)]);
        let bridge = Bridge::new(transport, file);
        let link = bridge.invite("alice", "Alice").unwrap();
        let fixture = fixture_resp(INVITATION);
        let expected = fixture["connLinkInvitation"]["connShortLink"]
            .as_str()
            .unwrap();
        assert_eq!(link, expected);
        assert!(link.starts_with("https://"));
    }

    #[test]
    fn contacts_parsed_from_contacts_list() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), fixture_resp(CONTACTS_LIST)]);
        let bridge = Bridge::new(transport, file);
        let contacts = bridge.contacts("alice", "Alice").unwrap();
        assert_eq!(
            contacts,
            vec![Contact {
                id: 3,
                name: "bob".to_string(),
                ready: true,
            }]
        );
    }

    #[test]
    fn messages_parsed_from_api_chat() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), fixture_resp(API_CHAT)]);
        let bridge = Bridge::new(transport.clone(), file);
        let messages = bridge
            .messages("alice", "Alice", ChatRef::Contact(3), None)
            .unwrap();
        let hello = messages.iter().find(|m| m.text == "hello bob").unwrap();
        assert!(!hello.mine, "directRcv is not mine");
        assert_eq!(hello.text, "hello bob");
        assert_eq!(hello.id, 8);
        assert_eq!(hello.at, "2026-12-11T10:10:13Z");
        assert_eq!(hello.from, "alice");
        let commands = transport.recorded();
        assert_eq!(commands.last().unwrap(), "/_get chat @3 count=100");
    }

    #[test]
    fn messages_after_uses_after_pagination() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), fixture_resp(API_CHAT)]);
        let bridge = Bridge::new(transport.clone(), file);
        let _ = bridge
            .messages("alice", "Alice", ChatRef::Contact(3), Some(5))
            .unwrap();
        assert_eq!(
            transport.recorded().last().unwrap(),
            "/_get chat @3 after=5 count=100"
        );
    }

    #[test]
    fn send_builds_exact_send_with_json_escaping() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), fixture_resp(NEW_CHAT_ITEMS_SENT)]);
        let bridge = Bridge::new(transport.clone(), file);

        let text = "a\"b\nc";
        let message = bridge
            .send("alice", "Alice", ChatRef::Contact(3), text)
            .unwrap();

        let expected_payload = r#"[{"msgContent":{"type":"text","text":"a\"b\nc"}}]"#;
        let expected_cmd = format!("/_send @3 json {expected_payload}");
        let commands = transport.recorded();
        assert_eq!(commands.last(), Some(&expected_cmd));
        assert_eq!(commands.first(), Some(&"/_user 3".to_string()));

        assert_eq!(
            message,
            Message {
                id: 8,
                at: "2026-12-11T10:10:13Z".to_string(),
                mine: true,
                from: String::new(),
                text: "hello bob".to_string(),
            }
        );

        let decoded: Vec<Value> = serde_json::from_str(
            commands
                .last()
                .unwrap()
                .trim_start_matches("/_send @3 json "),
        )
        .unwrap();
        assert_eq!(decoded[0]["msgContent"]["text"], text);
        assert_eq!(decoded[0]["msgContent"]["type"], "text");
    }

    #[test]
    fn chat_ref_rendering_and_kinds() {
        let contact = ChatRef::Contact(3);
        let group = ChatRef::Group(2);
        assert_eq!(contact.render(), "@3");
        assert_eq!(group.render(), "#2");
        assert_eq!(contact.to_string(), "@3");
        assert_eq!(group.to_string(), "#2");
        assert_eq!(ChatRef::Contact(3).render(), "@3");
        assert_eq!(ChatRef::Group(3).render(), "#3");
        assert_eq!(contact.id(), 3);
        assert_eq!(group.id(), 2);
        assert_eq!(contact.kind(), "contact");
        assert_eq!(group.kind(), "group");
        assert_eq!(ChatRef::from_kind("contact", 3).unwrap(), contact);
        assert_eq!(ChatRef::from_kind("group", 2).unwrap(), group);
        assert!(ChatRef::from_kind("other", 3).is_err());
    }

    #[test]
    fn group_name_validation() {
        let dir = tempfile::tempdir().unwrap();
        let transport = MockTransport::new(vec![]);
        let bridge = Bridge::new(transport.clone(), dir.path().join("users.json"));

        let long = "x".repeat(MAX_GROUP_NAME_CHARS + 1);
        let invalid = [
            "",
            long.as_str(),
            "a\nb",
            "a\rb",
            "a\tb",
            "a\0b",
            "a\u{1}b",
            "a\u{7f}b",
            "a\u{85}b",
        ];
        for name in invalid {
            let result = bridge.create_group("alice", "Alice", name);
            assert!(
                matches!(result, Err(Error::Invalid(_))),
                "name {name:?} was not refused"
            );
        }
        assert!(transport.recorded().is_empty(), "nothing was sent");

        check_group_name("x").unwrap();
        check_group_name(&"x".repeat(MAX_GROUP_NAME_CHARS)).unwrap();
        check_group_name(&long).unwrap_err();
        check_group_name("Alice \"The\" \\ Bob").unwrap();
        check_group_name("Super duper secure messaging").unwrap();
        check_group_name("Žltý kôň ✓").unwrap();
    }

    #[test]
    fn create_group_creates_and_links_with_json_escaped_name() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![
            active(),
            fixture_resp(GROUP_CREATED),
            active(),
            fixture_resp(GROUP_LINK_CREATED),
        ]);
        let bridge = Bridge::new(transport.clone(), file);

        let name = "Alice \"The\" \\ Bob";
        let (id, link) = bridge.create_group("alice", "Alice", name).unwrap();

        let fixture = fixture_resp(GROUP_CREATED);
        let group_id = fixture["groupInfo"]["groupId"].as_i64().unwrap();
        assert_eq!(id, group_id);
        let link_fixture = fixture_resp(GROUP_LINK_CREATED);
        let expected_link = link_fixture["groupLink"]["connLinkContact"]["connShortLink"]
            .as_str()
            .unwrap();
        assert_eq!(link, expected_link);

        let payload = serde_json::to_string(&json!({
            "displayName": name,
            "fullName": "",
        }))
        .unwrap();
        let commands = transport.recorded();
        assert_eq!(
            commands,
            vec![
                "/_user 3".to_string(),
                format!("/_group 3 {payload}"),
                "/_user 3".to_string(),
                format!("/_create link #{group_id} member"),
            ]
        );
        let sent_payload = commands[1].trim_start_matches("/_group 3 ");
        let parsed: Value = serde_json::from_str(sent_payload).unwrap();
        assert_eq!(parsed["displayName"], name);
        assert_eq!(parsed["fullName"], "");
    }

    #[test]
    fn create_group_falls_back_to_conn_full_link() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let mut link_resp = fixture_resp(GROUP_LINK_CREATED);
        let conn = link_resp
            .get_mut("groupLink")
            .and_then(|l| l.get_mut("connLinkContact"))
            .unwrap();
        let full = conn["connFullLink"].as_str().unwrap().to_string();
        conn["connShortLink"] = json!("");
        let transport = MockTransport::new(vec![
            active(),
            fixture_resp(GROUP_CREATED),
            active(),
            link_resp,
        ]);
        let bridge = Bridge::new(transport, file);
        let (_id, link) = bridge.create_group("alice", "Alice", "tax talk").unwrap();
        assert_eq!(link, full);
    }

    #[test]
    fn chats_returns_contacts_and_groups_from_fixtures() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![
            active(),
            fixture_resp(CONTACTS_LIST),
            active(),
            fixture_resp(GROUPS_LIST),
        ]);
        let bridge = Bridge::new(transport.clone(), file);
        let chats = bridge.chats("alice", "Alice").unwrap();

        let contacts = chats.iter().filter(|c| c.kind == "contact").count();
        let groups = chats.iter().filter(|c| c.kind == "group").count();
        assert_eq!(contacts, 1, "{chats:?}");
        assert_eq!(groups, 2, "{chats:?}");
        assert_eq!(chats.len(), 3);

        let contact = chats.iter().find(|c| c.kind == "contact").unwrap();
        assert_eq!(
            contact,
            &Chat {
                kind: "contact".into(),
                id: 3,
                name: "bob".into(),
                ready: true,
            }
        );
        let group = chats
            .iter()
            .find(|c| c.kind == "group" && c.id == 1)
            .unwrap();
        assert_eq!(
            group,
            &Chat {
                kind: "group".into(),
                id: 1,
                name: "tax talk".into(),
                ready: true,
            }
        );
        let group2 = chats
            .iter()
            .find(|c| c.kind == "group" && c.id == 2)
            .unwrap();
        assert!(group2.ready);
        assert_eq!(group2.name, "tax talk");

        let commands = transport.recorded();
        assert_eq!(
            commands,
            vec!["/_user 3", "/_contacts 3", "/_user 3", "/_groups 3",]
        );
    }

    #[test]
    fn group_member_status_determines_readiness() {
        let resp = json!({
            "type": "groupsList",
            "groups": [
                { "groupId": 1, "groupProfile": { "displayName": "a" }, "membership": { "memberStatus": "connected" } },
                { "groupId": 2, "groupProfile": { "displayName": "b" }, "membership": { "memberStatus": "creator" } },
                { "groupId": 3, "groupProfile": { "displayName": "c" }, "membership": { "memberStatus": "invited" } },
                { "groupId": 4, "groupProfile": { "displayName": "d" }, "membership": { "memberStatus": "accepted" } },
                { "groupId": 5, "groupProfile": { "displayName": "e" }, "membership": { "memberStatus": "left" } },
                { "groupId": 6, "groupProfile": { "displayName": "f" } },
            ],
        });
        let chats = parse_groups(&resp).unwrap();
        let ready: Vec<i64> = chats.iter().filter(|c| c.ready).map(|c| c.id).collect();
        assert_eq!(ready, vec![1, 2]);
    }

    #[test]
    fn group_messages_parsed_from_api_chat_group_exactly_one() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), fixture_resp(API_CHAT_GROUP)]);
        let bridge = Bridge::new(transport.clone(), file);
        let messages = bridge
            .messages("alice", "Alice", ChatRef::Group(1), None)
            .unwrap();
        assert_eq!(messages.len(), 1, "{messages:?}");
        let hello = &messages[0];
        assert_eq!(hello.text, "hello group");
        assert!(!hello.mine);
        assert_eq!(hello.from, "alice");
        assert_eq!(hello.id, 21);
        assert_eq!(hello.at, "2026-12-11T10:19:56Z");
        assert_eq!(
            transport.recorded().last().unwrap(),
            "/_get chat #1 count=100"
        );
    }

    #[test]
    fn group_messages_from_falls_back_to_local_display_name_and_mine_is_empty() {
        let item = json!({
            "chatDir": { "type": "groupRcv", "groupMember": { "localDisplayName": "bob_1", "memberProfile": {} } },
            "meta": { "itemId": 5, "itemTs": "2026-12-11T10:19:56Z" },
            "content": { "type": "rcvMsgContent", "msgContent": { "type": "text", "text": "x" } },
        });
        let m = parse_message(&item).unwrap();
        assert_eq!(m.from, "bob_1");
        assert!(!m.mine);

        let item = json!({
            "chatDir": { "type": "groupRcv", "groupMember": { "localDisplayName": "bob_1" } },
            "meta": { "itemId": 5, "itemTs": "2026-12-11T10:19:56Z" },
            "content": { "type": "rcvMsgContent", "msgContent": { "type": "text", "text": "x" } },
        });
        let m = parse_message(&item).unwrap();
        assert_eq!(m.from, "bob_1");

        let item = json!({
            "chatDir": { "type": "groupSnd" },
            "meta": { "itemId": 5, "itemTs": "2026-12-11T10:19:56Z" },
            "content": { "type": "sndMsgContent", "msgContent": { "type": "text", "text": "x" } },
        });
        let m = parse_message(&item).unwrap();
        assert!(m.mine);
        assert_eq!(m.from, "");
    }

    #[test]
    fn only_snd_rcv_msg_content_text_items_are_messages() {
        let base_meta = json!({ "itemId": 5, "itemTs": "2026-12-11T10:19:56Z", "itemText": "x" });
        // content type not message content
        let item = json!({
            "chatDir": { "type": "groupRcv", "groupMember": {} },
            "meta": base_meta,
            "content": { "type": "rcvGroupFeature" },
        });
        assert!(parse_message(&item).is_none());
        // message content but not text
        let item = json!({
            "chatDir": { "type": "groupRcv", "groupMember": {} },
            "meta": base_meta,
            "content": { "type": "rcvMsgContent", "msgContent": { "type": "image" } },
        });
        assert!(parse_message(&item).is_none());
        // sndMsgContent but msgContent type image
        let item = json!({
            "chatDir": { "type": "groupSnd" },
            "meta": base_meta,
            "content": { "type": "sndMsgContent", "msgContent": { "type": "image" } },
        });
        assert!(parse_message(&item).is_none());
    }

    #[test]
    fn send_to_group_builds_exact_send_with_json_escaping() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), fixture_resp(NEW_CHAT_ITEMS_GROUP_SENT)]);
        let bridge = Bridge::new(transport.clone(), file);

        let text = "a\"b\nc";
        let message = bridge
            .send("alice", "Alice", ChatRef::Group(2), text)
            .unwrap();

        let expected_payload = r#"[{"msgContent":{"type":"text","text":"a\"b\nc"}}]"#;
        let expected_cmd = format!("/_send #2 json {expected_payload}");
        let commands = transport.recorded();
        assert_eq!(commands.last(), Some(&expected_cmd));
        assert_eq!(commands.first(), Some(&"/_user 3".to_string()));

        assert!(message.mine);
        assert_eq!(message.from, "");
        assert_eq!(message.id, 38);
        assert_eq!(message.at, "2026-12-11T10:23:23Z");
    }

    #[test]
    fn connect_joins_group_links_with_sent_invitation() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), fixture_resp(SENT_INVITATION_GROUP)]);
        let bridge = Bridge::new(transport.clone(), file);
        let link_fixture = fixture_resp(GROUP_LINK_CREATED);
        let link = link_fixture["groupLink"]["connLinkContact"]["connShortLink"]
            .as_str()
            .unwrap()
            .to_string();
        bridge.connect("alice", "Alice", &link).unwrap();
        let commands = transport.recorded();
        assert_eq!(commands[0], "/_user 3");
        assert_eq!(commands[1], format!("/connect {link}"));
    }

    #[test]
    fn connect_accepts_sent_confirmation_and_contact_already_exists() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![
            active(),
            fixture_resp(SENT_CONFIRMATION),
            active(),
            json!({ "type": "contactAlreadyExists" }),
        ]);
        let bridge = Bridge::new(transport, file);
        bridge
            .connect("alice", "Alice", "https://smp6.simplex.im/i#x")
            .unwrap();
        bridge
            .connect("alice", "Alice", "https://smp6.simplex.im/i#x")
            .unwrap();
    }

    #[test]
    fn valid_links_accepted() {
        for link in [
            "https://example.com/i#x",
            "https://example.com/a#x",
            "https://example.com/c#x",
            "https://example.com/g#x",
            "https://smp6.simplex.im/i#SSfIclbOMQ1t6z_AmU-7p_3WBd5qwDbA/Uvl8jpZVrREkCc7e3NM0koTNo6DpMXZsYMni9tIeca0",
            "https://example.com:5225/i#x",
            "simplex:/invitation#x",
            "simplex:/a#x",
            "simplex:/c#x",
            "simplex:/g#x",
            "simplex:/invitation#/?v=6-8",
        ] {
            assert!(valid_link(link), "link {link:?} was refused");
        }
    }

    #[test]
    fn invalid_links_refused_without_sending_anything() {
        let dir = tempfile::tempdir().unwrap();
        let transport = MockTransport::new(vec![]);
        let bridge = Bridge::new(transport.clone(), dir.path().join("users.json"));

        let too_long = format!("https://example.com/i#{}", "x".repeat(2048));
        let mut invalid = vec!["".to_string(), "http://example.com/i#x".to_string()];
        invalid.extend([
            "HTTPS://example.com/i#x".into(),
            "https://example.com/i".into(),
            "https://example.com/i#".into(),
            "https://example.com/x#x".into(),
            "https://example.com/i#x extra".into(),
            "https://example.com/i#x\n".into(),
            "https://example.com/i#x\r".into(),
            "https://example.com/i#x\0".into(),
            "https:///i#x".into(),
            "https://user@example.com/i#x".into(),
            "https://example.com/i#x".replace("example", "exa mple"),
            "simplex:".into(),
            "simplex:/".into(),
            "simplex://invitation#x".into(),
            "simplex:/invitation#x y".into(),
            "simplex:/invitation#x\n".into(),
            too_long,
        ]);

        for link in &invalid {
            let result = bridge.connect("alice", "Alice", link);
            assert!(
                matches!(result, Err(Error::Invalid(_))),
                "link {link:?} was not refused"
            );
        }
        assert!(transport.recorded().is_empty(), "nothing was sent");
    }

    #[test]
    fn invalid_and_oversized_text_refused_without_sending_anything() {
        let dir = tempfile::tempdir().unwrap();
        let transport = MockTransport::new(vec![]);
        let bridge = Bridge::new(transport.clone(), dir.path().join("users.json"));

        let invalid = ["", "a\0b"];
        for text in invalid {
            let result = bridge.send("alice", "Alice", ChatRef::Contact(3), text);
            assert!(matches!(result, Err(Error::Invalid(_))));
        }
        let oversized = "a".repeat(MAX_TEXT_CHARS + 1);
        let result = bridge.send("alice", "Alice", ChatRef::Contact(3), &oversized);
        assert!(matches!(result, Err(Error::Invalid(_))));
        let result = bridge.send("alice", "Alice", ChatRef::Contact(-1), "hello");
        assert!(matches!(result, Err(Error::Invalid(_))));
        assert!(transport.recorded().is_empty(), "nothing was sent");
    }

    #[test]
    fn chat_cmd_error_is_typed_and_carries_only_the_error_type() {
        let dir = tempfile::tempdir().unwrap();
        let file = users_file_with(&dir, r#"{"alice":3}"#);
        let transport = MockTransport::new(vec![active(), chat_cmd_error("differentActiveUser")]);
        let bridge = Bridge::new(transport, file);
        let err = bridge.contacts("alice", "Alice").unwrap_err();
        match &err {
            Error::ChatCmdError(error_type) => assert_eq!(error_type, "differentActiveUser"),
            other => panic!("wrong error {other:?}"),
        }
        let shown = err.to_string();
        assert!(!shown.contains("SECRET MESSAGE TEXT"));
        assert!(!shown.contains("SECRET DISPLAY NAME"));
    }

    #[test]
    fn ws_transport_refuses_non_loopback_address() {
        let transport = WsTransport {
            addr: "192.0.2.1:5225".to_string(),
        };
        let err = transport.call("/users").unwrap_err();
        assert!(matches!(err, Error::NotLoopback));
        assert!(matches!(
            WsTransport {
                addr: "example.com:5225".to_string(),
            }
            .call("/users")
            .unwrap_err(),
            Error::NotLoopback
        ));
        assert!(parse_loopback("127.0.0.1:5225").is_some());
        assert!(parse_loopback("[::1]:5225").is_some());
        assert!(parse_loopback("localhost:5225").is_none());
        assert!(parse_loopback("127.0.0.1:5225").unwrap().ip().is_loopback());
    }

    #[test]
    fn shapes_serialise() {
        let contact = Contact {
            id: 3,
            name: "bob".into(),
            ready: true,
        };
        assert_eq!(
            serde_json::to_value(contact).unwrap(),
            json!({ "id": 3, "name": "bob", "ready": true })
        );
        let message = Message {
            id: 8,
            at: "2026-12-11T10:10:13Z".into(),
            mine: false,
            from: "alice".into(),
            text: "hello bob".into(),
        };
        assert_eq!(
            serde_json::to_value(message).unwrap(),
            json!({
                "id": 8,
                "at": "2026-12-11T10:10:13Z",
                "mine": false,
                "from": "alice",
                "text": "hello bob",
            })
        );
        let chat = Chat {
            kind: "group".into(),
            id: 2,
            name: "tax talk".into(),
            ready: true,
        };
        assert_eq!(
            serde_json::to_value(chat).unwrap(),
            json!({ "kind": "group", "id": 2, "name": "tax talk", "ready": true })
        );
    }
}
