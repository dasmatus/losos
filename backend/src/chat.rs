//! LosOS Chat: the box's Matrix homeserver (Synapse, `modules/chat.nix`)
//! and the parts of it lososd owns.
//!
//! Synapse keeps the rooms, the messages, the devices and their keys.
//! lososd decides who may use it, because nobody signs in to chat with a
//! Matrix password: there are none. lososd is registered with Synapse as
//! an application service whose namespace is every user on the box, and
//! that is the only way an account is made or a device signed in:
//!
//!   * `POST /api/chat/session` (behind LosOS Login, like every `/api/`
//!     route) makes the person's account the first time, `@<name>:<server>`,
//!     keeps their display name in step, and signs a device in for them with
//!     `m.login.application_service`. The page keeps the token; a page that
//!     has a device already names it, and gets the same device back, so its
//!     end-to-end keys stay valid.
//!   * nginx asks [`Chat::authorize`] about every request to the client and
//!     media APIs (`/internal/chat/authz`). It wants a live LosOS Login
//!     session (it asks Authelia with the request's own cookie), a person who
//!     is still on the box and not held to their own account, and, when the
//!     request carries a Matrix token, a token of that same person. So a
//!     person who signs out of LosOS Login, or is removed there, loses chat
//!     at their next request, and a token copied out of one person's browser
//!     opens nothing in another's.
//!   * Removing a person ([`Chat::close`]) also signs every one of their
//!     devices out of Synapse, so nothing they held keeps working anywhere.
//!   * Other Matrix apps (Element and the rest) sign in with single sign-on
//!     through LosOS Login. Synapse is configured with lososd as its CAS
//!     server: `/login/sso/redirect` reaches [`Chat::sso_ticket`] behind
//!     LosOS Login, which hands the browser a one-time ticket for Synapse,
//!     and Synapse checks it with [`Chat::cas_validate`] on loopback. Those
//!     apps hold a Matrix token and no LosOS Login cookie, so a request
//!     with a token alone is let through when the token's device is not
//!     one this page made, its person is still on the box and not held.
//!     A LosOS Chat page's devices still need the cookie: signing out of
//!     LosOS Login ends chat in the page as before.
//!
//! Chat belongs to the owner's account, `notshared`: Synapse runs as it and
//! keeps everything in its data folder. It needs no mesh, no edge and no
//! shared storage, so it is on wherever `losos.chat.enable` is.
//!
//! Everything goes over loopback as one HTTP/1.0 exchange (an answer to 1.0
//! is never chunked), behind the two traits below so the logic is tested
//! without either server.

use std::collections::{BTreeSet, HashMap};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};

/// How long a token's owner is remembered. A token never changes owner, so
/// this only bounds the map.
const WHOAMI_TTL: Duration = Duration::from_secs(300);
/// How many tokens are remembered at once.
const WHOAMI_MAX: usize = 1024;
/// The longest device name a page may give.
const DEVICE_NAME_MAX: usize = 64;

/// LosOS Repos's account in chat, which posts into repository rooms.
pub const GIT_BOT: &str = "losos-repos";
/// Its display name.
const GIT_BOT_NAME: &str = "LosOS Repos";
/// Notices sent since start, for their transaction IDs.
static NOTICES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A repository a room is made for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoRoom {
    /// The room's name.
    pub name: String,
    /// The repository's page, for the topic.
    pub url: String,
    /// Anyone may join, from any box.
    pub public: bool,
}

/// One notice into a room: plain text and the same as HTML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub text: String,
    pub html: String,
}

/// One tool call that an agent turn already finished. Only completed calls
/// reach the chat: the wire field carries `{ id, name, arguments }`, and the
/// absence of the field means there were none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentToolCall {
    /// The model's id for the call, used as a trace's secondary text.
    pub id: String,
    /// The tool that was called.
    pub name: String,
    /// The arguments exactly as the model wrote them, shown as code.
    pub arguments: String,
}

/// The replacement and traces of an edited agent message.
pub struct ThinkingEdit<'a> {
    /// The event the edit replaces.
    pub event_id: &'a str,
    /// The answer shown in the edited message.
    pub text: &'a str,
    /// The model's reasoning, when there is any.
    pub thinking: &'a str,
    /// Calls already finished in this turn.
    pub tool_calls: &'a [AgentToolCall],
}

/// What a person is called in chat: their display name, or their name.
fn shown_name(person: &crate::people::Person) -> String {
    match person.display_name.trim() {
        "" => person.name.clone(),
        shown => shown.to_string(),
    }
}

/// Why chat could not do what was asked.
#[derive(Debug, thiserror::Error)]
pub enum ChatError {
    /// The box runs no chat.
    #[error("LosOS Chat is off on this box")]
    Off,
    /// The homeserver does not answer yet (starting, restarting).
    #[error("LosOS Chat is starting; try again in a moment")]
    NotUp,
    /// Who is asking cannot use chat: the spare key, the edge, or a person
    /// a rule of LosOS Login holds to their own account.
    #[error("{0}")]
    NotForYou(String),
    /// The homeserver refused, with its own status and errcode.
    #[error("the homeserver answered {status}: {errcode}")]
    Homeserver { status: u16, errcode: String },
}

impl ChatError {
    pub fn status(&self) -> u16 {
        match self {
            ChatError::Off => 404,
            ChatError::NotUp => 503,
            ChatError::NotForYou(_) => 403,
            ChatError::Homeserver { .. } => 502,
        }
    }
}

/// One answer from a server on loopback.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Value,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn errcode(&self) -> String {
        self.body
            .get("errcode")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    }
}

/// The homeserver's client API, as lososd calls it.
pub trait Homeserver: Send + Sync {
    /// `path` is already encoded and may carry a query. `token` is sent as
    /// `Authorization: Bearer`.
    fn call(
        &self,
        method: &str,
        path: &str,
        token: &str,
        body: Option<&Value>,
    ) -> Result<Reply, ChatError>;
}

/// What a request to the client API carried, for LosOS Login's question.
#[derive(Debug, Clone, Default)]
pub struct Asked {
    pub cookie: Option<String>,
    pub original_url: String,
    pub original_method: String,
    pub forwarded_for: String,
}

/// LosOS Login's answer about a request: the person, with their groups, or
/// nobody.
pub trait LoginGate: Send + Sync {
    fn ask(&self, asked: &Asked) -> Result<Option<(String, Vec<String>)>, ChatError>;
}

/// How the box runs chat, from the environment `modules/chat.nix` sets.
#[derive(Debug, Clone)]
pub struct Config {
    /// `host:port` of Synapse on loopback.
    pub homeserver: String,
    /// The part after the colon in every user ID.
    pub server_name: String,
    /// The application service token, read at each use.
    pub as_token_file: PathBuf,
    /// `host:port` of LosOS Login (Authelia) on loopback.
    pub login: String,
    /// Whether other servers may reach this one.
    pub federation: bool,
    /// Where the devices LosOS Chat's pages hold are kept, so they keep
    /// needing a LosOS Login session across restarts. `None` keeps them in
    /// memory only.
    pub page_devices: Option<PathBuf>,
}

impl Config {
    pub fn from_env() -> Option<Config> {
        let homeserver = std::env::var("LOSOS_CHAT_HOMESERVER").ok()?;
        let homeserver = homeserver.trim().to_string();
        if !homeserver.starts_with("127.") {
            tracing::warn!(%homeserver, "LOSOS_CHAT_HOMESERVER is not on loopback; chat is off");
            return None;
        }
        let server_name = std::env::var("LOSOS_CHAT_SERVER_NAME").ok()?;
        let as_token_file = PathBuf::from(std::env::var_os("LOSOS_CHAT_AS_TOKEN_FILE")?);
        let login = std::env::var("LOSOS_CHAT_LOGIN").unwrap_or_else(|_| "127.0.0.1:9091".into());
        let federation = std::env::var("LOSOS_CHAT_FEDERATION").is_ok_and(|v| v == "1");
        let page_devices = std::env::var_os("LOSOS_CHAT_PAGE_DEVICES").map(PathBuf::from);
        Some(Config {
            homeserver,
            server_name: server_name.trim().to_string(),
            as_token_file,
            login,
            federation,
            page_devices,
        })
    }
}

/// A device signed in for a person.
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub user_id: String,
    pub access_token: String,
    pub device_id: String,
}

/// What `/internal/chat/authz` tells nginx.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Go on to the homeserver.
    Allow,
    /// No LosOS Login session (signed out, expired, removed): sign in.
    SignIn,
    /// Signed in, but not allowed this: a held person, or a token that is
    /// someone else's.
    Refuse,
}

/// Chat as lososd runs it. `None` inside when the box runs no chat.
pub struct Chat {
    inner: Option<Inner>,
}

struct Inner {
    config: Config,
    homeserver: Box<dyn Homeserver>,
    gate: Box<dyn LoginGate>,
    /// Token hash to (user ID, device ID, when it was learned).
    owners: Mutex<HashMap<[u8; 32], (Owner, Instant)>>,
    /// `user\ndevice` of every device a LosOS Chat page holds
    /// ([`Chat::session`]); `None` until read from `config.page_devices`.
    page_devices: Mutex<Option<BTreeSet<String>>>,
    /// Single sign-on tickets not yet checked: ticket to who and where.
    tickets: Mutex<HashMap<String, Ticket>>,
    /// Sign-in names whose account is made, with the display name it has.
    accounts: Mutex<HashMap<String, String>>,
    /// LosOS Login's answers being fetched now.
    asking: Flights,
}

/// LosOS Login's answer about a person, as [`LoginGate::ask`] gives it.
type Answer = Option<(String, Vec<String>)>;

/// Whose a token is: the user and the device it signs in.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Owner {
    user_id: String,
    device_id: String,
}

/// A single sign-on ticket ([`Chat::sso_ticket`]): it opens one sign-in,
/// for `name`, back to `redirect`, within [`TICKET_TTL`].
#[derive(Debug, Clone)]
struct Ticket {
    name: String,
    display_name: String,
    redirect: String,
    made: Instant,
}

/// How long a single sign-on ticket lasts: the browser goes straight from
/// lososd to Synapse with it.
const TICKET_TTL: Duration = Duration::from_secs(60);
/// How many tickets wait at once, at most.
const TICKETS_MAX: usize = 256;

/// The questions to LosOS Login in flight, by cookie and address. A page
/// sends many requests at once, each of which nginx checks; the ones that
/// arrive while LosOS Login is being asked about the same cookie wait for
/// that answer instead of asking again. Nothing is kept once it is given,
/// so a sign-out still ends chat at the next request. Chat's paths share one
/// rule in LosOS Login (`modules/identity.nix`), so the path is not part of
/// the key.
#[derive(Default)]
struct Flights(Mutex<HashMap<String, Arc<Flight>>>);

#[derive(Default)]
struct Flight {
    /// `Err(())` when the first asker's question failed.
    answer: Mutex<Option<Result<Answer, ()>>>,
    done: Condvar,
}

impl Flights {
    fn ask(&self, gate: &dyn LoginGate, asked: &Asked) -> Result<Answer, ChatError> {
        let key = format!(
            "{}\n{}",
            asked.cookie.as_deref().unwrap_or(""),
            asked.forwarded_for
        );
        let (flight, first) = {
            let mut all = lock(&self.0);
            match all.get(&key) {
                Some(f) => (f.clone(), false),
                None => {
                    let f = Arc::new(Flight::default());
                    all.insert(key.clone(), f.clone());
                    (f, true)
                }
            }
        };
        if first {
            let answer = gate.ask(asked);
            *lock(&flight.answer) = Some(answer.as_ref().map(Clone::clone).map_err(|_| ()));
            lock(&self.0).remove(&key);
            flight.done.notify_all();
            return answer;
        }
        let slot = lock(&flight.answer);
        let (slot, _) = flight
            .done
            .wait_timeout_while(slot, Duration::from_secs(30), |a| a.is_none())
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match slot.as_ref() {
            Some(Ok(answer)) => Ok(answer.clone()),
            _ => Err(ChatError::NotUp),
        }
    }
}

impl Chat {
    #[must_use]
    pub fn off() -> Chat {
        Chat { inner: None }
    }

    #[must_use]
    pub fn from_env() -> Chat {
        match Config::from_env() {
            Some(config) => {
                let homeserver = Box::new(Loopback(config.homeserver.clone()));
                let gate = Box::new(Authelia(config.login.clone()));
                Chat::new(config, homeserver, gate)
            }
            None => Chat::off(),
        }
    }

    #[must_use]
    pub fn new(config: Config, homeserver: Box<dyn Homeserver>, gate: Box<dyn LoginGate>) -> Chat {
        Chat {
            inner: Some(Inner {
                config,
                homeserver,
                gate,
                owners: Mutex::new(HashMap::new()),
                page_devices: Mutex::new(None),
                tickets: Mutex::new(HashMap::new()),
                accounts: Mutex::new(HashMap::new()),
                asking: Flights::default(),
            }),
        }
    }

    /// Whether the box runs chat now: `losos.chat.enable` is on
    /// (`modules/chat.nix` sets the environment only then).
    #[must_use]
    pub fn live(&self) -> bool {
        self.inner.is_some()
    }

    fn inner(&self) -> Result<&Inner, ChatError> {
        self.inner.as_ref().ok_or(ChatError::Off)
    }

    /// The part after the colon in every user ID here, when chat runs.
    #[must_use]
    pub fn server_name(&self) -> Option<&str> {
        self.inner.as_ref().map(|i| i.config.server_name.as_str())
    }

    /// The Matrix user ID of a LosOS Login name on this box.
    pub fn user_id(&self, name: &str) -> Result<String, ChatError> {
        Ok(format!("@{name}:{}", self.inner()?.config.server_name))
    }

    /// `GET /api/chat`: whether the box runs chat and whether it answers.
    #[must_use]
    pub fn view(&self) -> Value {
        let Some(inner) = &self.inner else {
            return json!({ "available": false, "reason": "off" });
        };
        let up = inner
            .homeserver
            .call("GET", "/_matrix/client/versions", "", None)
            .is_ok_and(|r| r.status == 200);
        json!({
            "available": up,
            "reason": if up { "up" } else { "starting" },
            "serverName": inner.config.server_name,
            "federation": inner.config.federation,
        })
    }

    /// Make `name`'s account if it is not there yet, and keep its display
    /// name the one LosOS Login has. Remembered per name and display name,
    /// so a page load asks the homeserver nothing it already said.
    fn account(&self, token: &str, name: &str, display_name: &str) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let hs = &*inner.homeserver;
        let user_id = self.user_id(name)?;
        let wanted = if display_name.trim().is_empty() {
            name
        } else {
            display_name.trim()
        };
        if lock(&inner.accounts).get(name).is_some_and(|d| d == wanted) {
            return Ok(user_id);
        }

        let made = hs.call(
            "POST",
            "/_matrix/client/v3/register",
            token,
            Some(&json!({
                "type": "m.login.application_service",
                "username": name,
                "inhibit_login": true,
            })),
        )?;
        match (made.status, made.errcode().as_str()) {
            (200, _) | (400, "M_USER_IN_USE") => {}
            (status, _) => {
                return Err(ChatError::Homeserver {
                    status,
                    errcode: made.errcode(),
                })
            }
        }

        // Set only when it differs: each change is an event in every room.
        let as_user = format!("user_id={}", encode(&user_id));
        let profile = format!(
            "/_matrix/client/v3/profile/{}/displayname",
            encode(&user_id)
        );
        let now = hs.call("GET", &format!("{profile}?{as_user}"), token, None)?;
        let current = now.body.get("displayname").and_then(Value::as_str);
        if current != Some(wanted) {
            let set = hs.call(
                "PUT",
                &format!("{profile}?{as_user}"),
                token,
                Some(&json!({ "displayname": wanted })),
            )?;
            if set.status != 200 {
                tracing::warn!(status = set.status, user = %user_id, "chat display name not set");
                return Ok(user_id);
            }
        }
        lock(&inner.accounts).insert(name.to_string(), wanted.to_string());
        Ok(user_id)
    }

    /// Mint (or refresh the display name of) a LosOS Tag assistant's
    /// Matrix user. Create/edit of a bot calls this so the room list
    /// shows the friendly name before the first reply.
    pub fn ensure_agent(&self, localpart: &str, display: &str) -> Result<String, ChatError> {
        let token = self.inner()?.as_token()?;
        self.account(&token, localpart, display)
    }

    /// `GET /api/chat/people`: everyone on the box who can use chat, each
    /// with an account made, so a person can be found and invited before
    /// they ever opened chat. The homeserver's own directory lists only
    /// people who already share a room.
    pub fn people(&self, everyone: &[crate::people::Listed]) -> Result<Vec<Value>, ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let mut out = Vec::new();
        for person in everyone {
            if person.disabled || person.groups.iter().any(|g| g == crate::people::LOCKED) {
                continue;
            }
            let user_id = self.account(&token, &person.name, &person.display_name)?;
            let shown = if person.display_name.trim().is_empty() {
                person.name.clone()
            } else {
                person.display_name.trim().to_string()
            };
            out.push(json!({ "userId": user_id, "displayName": shown }));
        }
        Ok(out)
    }

    /// `POST /api/chat/session`: make the person's account if it is not
    /// there yet, and sign a device in for them. `device` is the device the
    /// page had, to keep; `device_name` what the page calls itself.
    pub fn session(
        &self,
        person: &crate::people::Person,
        device: Option<&str>,
        device_name: Option<&str>,
    ) -> Result<Session, ChatError> {
        let inner = self.inner()?;
        if person.groups.iter().any(|g| g == crate::people::LOCKED) {
            return Err(ChatError::NotForYou(
                "finish what LosOS Login asks of your account first".to_string(),
            ));
        }
        let token = inner.as_token()?;
        let hs = &*inner.homeserver;
        let user_id = self.account(&token, &person.name, &person.display_name)?;

        let mut login = json!({
            "type": "m.login.application_service",
            "identifier": { "type": "m.id.user", "user": person.name },
            "initial_device_display_name": device_name
                .map(clean_device_name)
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| "LosOS Chat".to_string()),
        });
        if let Some(device) = device.filter(|d| valid_device_id(d)) {
            login["device_id"] = json!(device);
        }
        let answer = hs.call("POST", "/_matrix/client/v3/login", &token, Some(&login))?;
        if answer.status != 200 {
            return Err(ChatError::Homeserver {
                status: answer.status,
                errcode: answer.errcode(),
            });
        }
        let field = |k: &str| {
            answer
                .body
                .get(k)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or(ChatError::Homeserver {
                    status: 200,
                    errcode: format!("no {k} in the login answer"),
                })
        };
        let session = Session {
            user_id: field("user_id")?,
            access_token: field("access_token")?,
            device_id: field("device_id")?,
        };
        if session.user_id != user_id {
            return Err(ChatError::Homeserver {
                status: 200,
                errcode: "the login answer names someone else".to_string(),
            });
        }
        inner.remember(
            &session.access_token,
            Owner {
                user_id: session.user_id.clone(),
                device_id: session.device_id.clone(),
            },
        );
        inner.keep_page_device(&session.user_id, &session.device_id);
        Ok(session)
    }

    /// Hide a message a moderator acted on: redact it as the person who
    /// sent it, which the homeserver always allows, through the
    /// application service. Its text and media are gone from every device
    /// that syncs; the room keeps a "message deleted" in its place.
    pub fn redact(
        &self,
        sender: &str,
        room: &str,
        event: &str,
        reason: &str,
    ) -> Result<(), ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let hs = &*inner.homeserver;
        let user_id = self.user_id(sender)?;
        // One transaction per event, so a second try is the same redaction.
        let txn = format!("losos-moderation-{}", encode(event).replace('%', ""));
        let path = format!(
            "/_matrix/client/v3/rooms/{}/redact/{}/{}?user_id={}",
            encode(room),
            encode(event),
            txn,
            encode(&user_id)
        );
        let out = hs.call("PUT", &path, &token, Some(&json!({ "reason": reason })))?;
        if out.status != 200 {
            return Err(ChatError::Homeserver {
                status: out.status,
                errcode: out.errcode(),
            });
        }
        Ok(())
    }

    /// Sign every device of a person out of the homeserver: they were
    /// removed from LosOS Login. An account that never used chat has
    /// nothing to sign out.
    pub fn close(&self, name: &str) -> Result<(), ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let hs = &*inner.homeserver;
        let login = hs.call(
            "POST",
            "/_matrix/client/v3/login",
            &token,
            Some(&json!({
                "type": "m.login.application_service",
                "identifier": { "type": "m.id.user", "user": name },
                "initial_device_display_name": "LosOS sign-out",
            })),
        )?;
        let Some(theirs) = login
            .body
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|_| login.status == 200)
        else {
            // Refused: nothing to sign out. (A homeserver that signs in even
            // a name that never used chat has that device ended by
            // logout/all below, so either way nothing is left signed in.)
            return Ok(());
        };
        let out = hs.call(
            "POST",
            "/_matrix/client/v3/logout/all",
            theirs,
            Some(&json!({})),
        )?;
        if out.status != 200 {
            return Err(ChatError::Homeserver {
                status: out.status,
                errcode: out.errcode(),
            });
        }
        lock(&inner.owners).clear();
        lock(&inner.accounts).remove(name);
        Ok(())
    }

    /// `/internal/chat/authz`: may this request reach the homeserver?
    /// `token` is the Matrix token it carries, if any. `muted` says whether
    /// a moderator has muted someone (`crate::moderation`): they keep
    /// reading, and nothing they would say reaches a room.
    pub fn authorize(
        &self,
        people: &crate::people::People,
        asked: &Asked,
        token: Option<&str>,
        muted: &dyn Fn(&str) -> bool,
    ) -> Result<Verdict, ChatError> {
        let inner = self.inner()?;
        let url = &asked.original_url;
        if asked.cookie.as_deref().is_none_or(str::is_empty) {
            return self.authorize_app(people, asked, token, muted);
        }
        let Some((name, groups)) = inner.asking.ask(inner.gate.as_ref(), asked)? else {
            tracing::info!(%url, "chat: LosOS Login does not know the cookie");
            return Ok(Verdict::SignIn);
        };
        // Still on the box: LosOS Login reads the people file on every
        // request, and so does this.
        let person = people.get(&name).ok().flatten();
        let Some(person) = person else {
            tracing::info!(%url, %name, "chat: no such person");
            return Ok(Verdict::SignIn);
        };
        if person
            .groups
            .iter()
            .chain(groups.iter())
            .any(|g| g == crate::people::LOCKED)
        {
            return Ok(Verdict::Refuse);
        }
        if muted(&person.name) && speaks(&asked.original_method, url) {
            tracing::info!(%url, name = %person.name, "chat: muted");
            return Ok(Verdict::Refuse);
        }
        let Some(token) = token.filter(|t| !t.is_empty()) else {
            return Ok(Verdict::Allow);
        };
        match inner.owner_of(token)? {
            Some(owner) if owner.user_id == self.user_id(&person.name)? => Ok(Verdict::Allow),
            Some(owner) => {
                let owner = owner.user_id;
                tracing::info!(%url, %owner, name = %person.name, "chat: someone else's token");
                Ok(Verdict::Refuse)
            }
            // A token the homeserver does not know: let the homeserver say
            // so, in its own words, so the page signs the device in again.
            None => Ok(Verdict::Allow),
        }
    }

    /// A request with no LosOS Login cookie: another Matrix app, which
    /// signed in with single sign-on and holds only its Matrix token. It
    /// goes on when the token's device is not a LosOS Chat page's, and its
    /// person is still on the box, not held, and not muted for what the
    /// request does. Without a token only the steps of signing in go on.
    fn authorize_app(
        &self,
        people: &crate::people::People,
        asked: &Asked,
        token: Option<&str>,
        muted: &dyn Fn(&str) -> bool,
    ) -> Result<Verdict, ChatError> {
        let inner = self.inner()?;
        let url = &asked.original_url;
        let Some(token) = token.filter(|t| !t.is_empty()) else {
            if signs_in(&asked.original_method, url) {
                return Ok(Verdict::Allow);
            }
            tracing::info!(%url, "chat: no LosOS Login cookie and no token");
            return Ok(Verdict::SignIn);
        };
        // A token the homeserver does not know: it says so in its own words.
        let Some(owner) = inner.owner_of(token)? else {
            return Ok(Verdict::Allow);
        };
        if inner.is_page_device(&owner) {
            tracing::info!(%url, "chat: a LosOS Chat device without its LosOS Login session");
            return Ok(Verdict::SignIn);
        }
        let Some(name) = owner
            .user_id
            .strip_prefix('@')
            .and_then(|id| id.strip_suffix(&format!(":{}", inner.config.server_name)))
        else {
            return Ok(Verdict::Refuse);
        };
        let Some(person) = people.get(name).ok().flatten() else {
            tracing::info!(%url, %name, "chat: a token of someone not on the box");
            return Ok(Verdict::Refuse);
        };
        if person.groups.iter().any(|g| g == crate::people::LOCKED) {
            return Ok(Verdict::Refuse);
        }
        if muted(&person.name) && speaks(&asked.original_method, url) {
            tracing::info!(%url, name = %person.name, "chat: muted");
            return Ok(Verdict::Refuse);
        }
        Ok(Verdict::Allow)
    }

    /// `GET /api/chat/sso?redirectUrl=` (which nginx reaches from Synapse's
    /// `/login/sso/redirect`, behind LosOS Login): make the person's
    /// account if it is not there yet and a ticket for one sign-in. The
    /// answer is where the browser goes next: Synapse's CAS ticket address
    /// on this same host, which checks the ticket with [`Chat::cas_validate`]
    /// and sends the app its login token.
    pub fn sso_ticket(
        &self,
        person: &crate::people::Person,
        redirect: &str,
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        if person.groups.iter().any(|g| g == crate::people::LOCKED) {
            return Err(ChatError::NotForYou(
                "finish what LosOS Login asks of your account first".to_string(),
            ));
        }
        if redirect.is_empty() || redirect.len() > 2048 {
            return Err(ChatError::NotForYou("no app to sign in to".to_string()));
        }
        let token = inner.as_token()?;
        self.account(&token, &person.name, &person.display_name)?;
        let mut bytes = [0u8; 24];
        rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut bytes);
        let ticket: String = std::iter::once("ST-".to_string())
            .chain(bytes.iter().map(|b| format!("{b:02x}")))
            .collect();
        {
            let mut tickets = lock(&inner.tickets);
            tickets.retain(|_, t| t.made.elapsed() < TICKET_TTL);
            if tickets.len() >= TICKETS_MAX {
                return Err(ChatError::NotUp);
            }
            tickets.insert(
                ticket.clone(),
                Ticket {
                    name: person.name.clone(),
                    display_name: shown_name(person),
                    redirect: redirect.to_string(),
                    made: Instant::now(),
                },
            );
        }
        Ok(format!(
            "/_matrix/client/r0/login/cas/ticket?redirectUrl={}&ticket={ticket}",
            encode(redirect)
        ))
    }

    /// `GET /internal/chat/cas/proxyValidate?ticket=&service=`: Synapse's
    /// question about a ticket, as CAS 2.0 asks it. A ticket answers once,
    /// within a minute, and only for the address it was made for. The
    /// answer is CAS's XML: the person's name, which Synapse maps to their
    /// existing account, and their display name.
    pub fn cas_validate(&self, ticket: &str, service: &str) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let refuse = |code: &str| {
            Ok(format!(
                "<cas:serviceResponse xmlns:cas=\"http://www.yale.edu/tp/cas\">\
                 <cas:authenticationFailure code=\"{code}\">refused</cas:authenticationFailure>\
                 </cas:serviceResponse>"
            ))
        };
        let Some(found) = lock(&inner.tickets).remove(ticket) else {
            return refuse("INVALID_TICKET");
        };
        if found.made.elapsed() >= TICKET_TTL {
            return refuse("INVALID_TICKET");
        }
        // Synapse's own address for the ticket, with the app's redirect.
        let ours = format!(
            "https://{}/_matrix/client/r0/login/cas/ticket",
            inner.config.server_name
        );
        let redirect = url::Url::parse(service).ok().and_then(|u| {
            let base = format!(
                "{}://{}{}",
                u.scheme(),
                u.host_str().unwrap_or(""),
                u.path()
            );
            (base == ours).then(|| {
                u.query_pairs()
                    .find(|(k, _)| k == "redirectUrl")
                    .map(|(_, v)| v.into_owned())
            })?
        });
        if redirect.as_deref() != Some(found.redirect.as_str()) {
            return refuse("INVALID_SERVICE");
        }
        Ok(format!(
            "<cas:serviceResponse xmlns:cas=\"http://www.yale.edu/tp/cas\">\
             <cas:authenticationSuccess><cas:user>{}</cas:user>\
             <cas:attributes><cas:displayname>{}</cas:displayname></cas:attributes>\
             </cas:authenticationSuccess></cas:serviceResponse>",
            xml_text(&found.name),
            xml_text(&found.display_name)
        ))
    }

    /// `POST /api/chat/openid`: a Matrix OpenID token for the person. Another
    /// box checks it at this one's federation API
    /// (`/_matrix/federation/v1/openid/userinfo`) and learns their chat
    /// address and nothing else; LosOS Repos signs people of other boxes in
    /// that way (`crate::forge::matrix`). It lasts as long as Synapse says,
    /// an hour.
    pub fn openid(&self, person: &crate::people::Person) -> Result<Value, ChatError> {
        let inner = self.inner()?;
        if person.groups.iter().any(|g| g == crate::people::LOCKED) {
            return Err(ChatError::NotForYou(
                "finish what LosOS Login asks of your account first".to_string(),
            ));
        }
        let token = inner.as_token()?;
        let user_id = self.account(&token, &person.name, &person.display_name)?;
        let answer = inner.homeserver.call(
            "POST",
            &format!(
                "/_matrix/client/v3/user/{}/openid/request_token?user_id={}",
                encode(&user_id),
                encode(&user_id)
            ),
            &token,
            Some(&json!({})),
        )?;
        let access_token = answer
            .body
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|_| answer.status == 200);
        let Some(access_token) = access_token else {
            return Err(ChatError::Homeserver {
                status: answer.status,
                errcode: answer.errcode(),
            });
        };
        Ok(json!({
            "access_token": access_token,
            "token_type": "Bearer",
            "matrix_server_name": inner.config.server_name,
            "expires_in": answer.body.get("expires_in").cloned().unwrap_or(json!(3600)),
            "user_id": user_id,
            "display_name": shown_name(person),
        }))
    }

    /// The account LosOS Repos's notices come from, made the first time.
    fn git_bot(&self, token: &str) -> Result<String, ChatError> {
        self.account(token, GIT_BOT, GIT_BOT_NAME)
    }

    /// Make a room for a repository, as `person` (its administrator; the
    /// caller checked), with LosOS Repos's account in it to post what happens.
    /// Anyone may join the room of a public repository, from any box; the
    /// room of any other is by invitation.
    pub fn git_room(
        &self,
        person: &crate::people::Person,
        repo: &RepoRoom,
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let hs = &*inner.homeserver;
        let user_id = self.account(&token, &person.name, &person.display_name)?;
        let bot = self.git_bot(&token)?;
        let made = hs.call(
            "POST",
            &format!("/_matrix/client/v3/createRoom?user_id={}", encode(&user_id)),
            &token,
            Some(&json!({
                "name": repo.name,
                "topic": format!("LosOS Repos: {}", repo.url),
                "preset": if repo.public { "public_chat" } else { "private_chat" },
                "visibility": "private",
                "invite": [bot],
            })),
        )?;
        let room = made
            .body
            .get("room_id")
            .and_then(Value::as_str)
            .filter(|_| made.status == 200)
            .map(str::to_string);
        let Some(room) = room else {
            return Err(ChatError::Homeserver {
                status: made.status,
                errcode: made.errcode(),
            });
        };
        let joined = hs.call(
            "POST",
            &format!(
                "/_matrix/client/v3/rooms/{}/join?user_id={}",
                encode(&room),
                encode(&bot)
            ),
            &token,
            Some(&json!({})),
        )?;
        if joined.status != 200 {
            return Err(ChatError::Homeserver {
                status: joined.status,
                errcode: joined.errcode(),
            });
        }
        Ok(room)
    }

    /// Make an encrypted, private room for a LosOS Office document, as its
    /// owner. Everyone with access to the document is invited at creation,
    /// along with LosOS Office's account, which posts the comment events.
    pub fn office_room(
        &self,
        owner: &str,
        name: &str,
        topic: &str,
        invite: &[String],
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let hs = &*inner.homeserver;
        // The room is made by the document's owner, whose account may not
        // exist yet on a box where no one has used chat before.
        let local = owner
            .strip_prefix('@')
            .and_then(|id| id.split(':').next())
            .unwrap_or(owner);
        let owner_id = self.account(&token, local, local)?;
        let bot = self.account(
            &token,
            crate::office_rooms::OFFICE_BOT,
            crate::office_rooms::OFFICE_BOT_NAME,
        )?;
        let mut invited = vec![bot.clone()];
        invited.extend(
            invite
                .iter()
                .filter(|id| id.as_str() != owner_id.as_str())
                .cloned(),
        );
        let made = hs.call(
            "POST",
            &format!(
                "/_matrix/client/v3/createRoom?user_id={}",
                encode(&owner_id)
            ),
            &token,
            Some(&json!({
                "name": name,
                "topic": topic,
                "preset": "private_chat",
                "visibility": "private",
                "invite": invited,
                "initial_state": [{
                    "type": "m.room.encryption",
                    "state_key": "",
                    "content": { "algorithm": "m.megolm.v1.aes-sha2" },
                }],
            })),
        )?;
        let room = made
            .body
            .get("room_id")
            .and_then(Value::as_str)
            .filter(|_| made.status == 200)
            .map(str::to_string);
        let Some(room) = room else {
            return Err(ChatError::Homeserver {
                status: made.status,
                errcode: made.errcode(),
            });
        };
        let joined = hs.call(
            "POST",
            &format!(
                "/_matrix/client/v3/rooms/{}/join?user_id={}",
                encode(&room),
                encode(&bot)
            ),
            &token,
            Some(&json!({})),
        )?;
        if joined.status != 200 {
            return Err(ChatError::Homeserver {
                status: joined.status,
                errcode: joined.errcode(),
            });
        }
        Ok(room)
    }

    /// Invite or remove a member of a document's room as access to the
    /// document is granted or revoked. `as_user` is the room's creator, the
    /// document's owner, whose power level allows both.
    pub fn office_member(
        &self,
        room: &str,
        as_user: &str,
        member: &str,
        remove: bool,
    ) -> Result<(), ChatError> {
        if member == as_user {
            return Ok(());
        }
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let (action, body) = if remove {
            (
                "kick",
                json!({ "user_id": member, "reason": "No longer has access to the document." }),
            )
        } else {
            ("invite", json!({ "user_id": member }))
        };
        let answer = inner.homeserver.call(
            "POST",
            &format!(
                "/_matrix/client/v3/rooms/{}/{action}?user_id={}",
                encode(room),
                encode(as_user)
            ),
            &token,
            Some(&body),
        )?;
        // An already-invited or already-kicked member needs no second action.
        if answer.status == 200 || answer.errcode() == "M_FORBIDDEN" {
            return Ok(());
        }
        Err(ChatError::Homeserver {
            status: answer.status,
            errcode: answer.errcode(),
        })
    }

    /// The people invited to or joined in a document's room, as Matrix IDs.
    /// A sync compares this with who has access to the document now.
    pub fn office_members(&self, room: &str, as_user: &str) -> Result<BTreeSet<String>, ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let answer = inner.homeserver.call(
            "GET",
            &format!(
                "/_matrix/client/v3/rooms/{}/members?user_id={}",
                encode(room),
                encode(as_user)
            ),
            &token,
            None,
        )?;
        if answer.status != 200 {
            return Err(ChatError::Homeserver {
                status: answer.status,
                errcode: answer.errcode(),
            });
        }
        let mut out = BTreeSet::new();
        if let Some(chunk) = answer.body.get("chunk").and_then(Value::as_array) {
            for event in chunk {
                let content = event.get("content").and_then(Value::as_object);
                let member = event.get("state_key").and_then(Value::as_str);
                let inside = content
                    .and_then(|c| c.get("membership"))
                    .and_then(Value::as_str)
                    .is_some_and(|m| m == "join" || m == "invite");
                if inside {
                    if let Some(member) = member {
                        out.insert(member.to_string());
                    }
                }
            }
        }
        Ok(out)
    }

    /// Post a custom document event as LosOS Office's account.
    pub fn office_event(
        &self,
        room: &str,
        event_type: &str,
        content: &Value,
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let bot = self.account(
            &token,
            crate::office_rooms::OFFICE_BOT,
            crate::office_rooms::OFFICE_BOT_NAME,
        )?;
        let txn = format!(
            "office-{}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            NOTICES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let sent = inner.homeserver.call(
            "PUT",
            &format!(
                "/_matrix/client/v3/rooms/{}/send/{}/{}?user_id={}",
                encode(room),
                encode(event_type),
                encode(&txn),
                encode(&bot)
            ),
            &token,
            Some(content),
        )?;
        if sent.status != 200 {
            return Err(ChatError::Homeserver {
                status: sent.status,
                errcode: sent.errcode(),
            });
        }
        sent.body
            .get("event_id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ChatError::Homeserver {
                status: sent.status,
                errcode: "the homeserver answered without an event id".into(),
            })
    }

    /// Join the account of `agent_localpart` to `room`: an invited
    /// assistant joins the chat that invited it, so a direct chat made in
    /// the picker needs no second step. The application service's token
    /// speaks for its own namespace's users.
    pub fn agent_join(
        &self,
        room: &str,
        agent_localpart: &str,
        display: &str,
    ) -> Result<(), ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let agent = self.account(&token, agent_localpart, display)?;
        let joined = inner.homeserver.call(
            "POST",
            &format!(
                "/_matrix/client/v3/rooms/{}/join?user_id={}",
                encode(room),
                encode(&agent)
            ),
            &token,
            Some(&json!({})),
        )?;
        if joined.status != 200 {
            return Err(ChatError::Homeserver {
                status: joined.status,
                errcode: joined.errcode(),
            });
        }
        Ok(())
    }

    /// Post a notice into `room` as LosOS Repos's account.
    pub fn git_notice(&self, room: &str, notice: &Notice) -> Result<(), ChatError> {
        self.agent_message(
            room,
            GIT_BOT,
            GIT_BOT_NAME,
            &notice.text,
            Some(&notice.html),
        )
        .map(|_| ())
    }

    /// Post a message into `room` as one of the box's own agents: LosOS
    /// Git's bot (`@losos-repos`) or a LosOS Tag assistant
    /// (`@tag-<slug>`). The application service mints the account once
    /// ([`Self::account`]) and sends with its own `user_id`, which is the
    /// only way a program posts as someone on this homeserver.
    pub fn agent_message(
        &self,
        room: &str,
        agent_localpart: &str,
        display: &str,
        text: &str,
        html: Option<&str>,
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let agent = self.account(&token, agent_localpart, display)?;
        let txn = format!(
            "{}-{}-{}",
            agent_localpart,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            NOTICES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let sent = inner.homeserver.call(
            "PUT",
            &format!(
                "/_matrix/client/v3/rooms/{}/send/m.room.message/{}?user_id={}",
                encode(room),
                encode(&txn),
                encode(&agent)
            ),
            &token,
            Some(&{
                let with_html = html.filter(|h| !h.trim().is_empty());
                match with_html {
                    Some(html) => json!({
                        "msgtype": "m.notice",
                        "body": text,
                        "format": "org.matrix.custom.html",
                        "formatted_body": html,
                    }),
                    None => json!({
                        "msgtype": "m.notice",
                        "body": text,
                    }),
                }
            }),
        )?;
        if sent.status != 200 {
            return Err(ChatError::Homeserver {
                status: sent.status,
                errcode: sent.errcode(),
            });
        }
        sent.body
            .get("event_id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ChatError::Homeserver {
                status: sent.status,
                errcode: "the homeserver answered without an event id".into(),
            })
    }

    /// Rewrite one of the box's own agent messages. The same send, as an
    /// `m.replace` relation, so the chat shows it as an edit of the one
    /// line instead of a second message: an ask's "thinking" line becomes
    /// the answer when the turn is done.
    pub fn agent_edit(
        &self,
        room: &str,
        agent_localpart: &str,
        display: &str,
        event_id: &str,
        text: &str,
    ) -> Result<(), ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let agent = self.account(&token, agent_localpart, display)?;
        let txn = format!(
            "{}-{}-{}",
            agent_localpart,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            NOTICES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let sent = inner.homeserver.call(
            "PUT",
            &format!(
                "/_matrix/client/v3/rooms/{}/send/m.room.message/{}?user_id={}",
                encode(room),
                encode(&txn),
                encode(&agent)
            ),
            &token,
            Some(&json!({
                "msgtype": "m.notice",
                "body": format!("* {text}"),
                "m.new_content": { "msgtype": "m.notice", "body": text },
                "m.relates_to": { "rel_type": "m.replace", "event_id": event_id },
            })),
        )?;
        if sent.status != 200 {
            return Err(ChatError::Homeserver {
                status: sent.status,
                errcode: sent.errcode(),
            });
        }
        Ok(())
    }

    /// Post an agent message carrying a **thinking trace**: the answer in
    /// `body`, the model's reasoning in `org.losos.thinking`, and any
    /// completed calls in `org.losos.tool_calls`. Both are rendered by the
    /// chat as collapsible traces distinct from the final answer. `m.notice`,
    /// same as [`Self::agent_message`]; keyless; nothing extra.
    pub fn agent_message_thinking(
        &self,
        room: &str,
        agent_localpart: &str,
        display: &str,
        text: &str,
        thinking: &str,
        tool_calls: &[AgentToolCall],
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let agent = self.account(&token, agent_localpart, display)?;
        let txn = format!(
            "{}-{}-{}",
            agent_localpart,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            NOTICES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let mut content = json!({
            "msgtype": "m.notice",
            "body": text,
        });
        if !thinking.trim().is_empty() {
            content["org.losos.thinking"] = json!(thinking);
        }
        if !tool_calls.is_empty() {
            content["org.losos.tool_calls"] = json!(tool_calls);
        }
        let sent = inner.homeserver.call(
            "PUT",
            &format!(
                "/_matrix/client/v3/rooms/{}/send/m.room.message/{}?user_id={}",
                encode(room),
                encode(&txn),
                encode(&agent)
            ),
            &token,
            Some(&content),
        )?;
        if sent.status != 200 {
            return Err(ChatError::Homeserver {
                status: sent.status,
                errcode: sent.errcode(),
            });
        }
        sent.body
            .get("event_id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ChatError::Homeserver {
                status: sent.status,
                errcode: "the homeserver answered without an event id".into(),
            })
    }

    /// [`Self::agent_edit`] that also carries a **thinking trace** in
    /// `org.losos.thinking` and completed calls in `org.losos.tool_calls`
    /// (both top-level and inside `m.new_content`), preserving the single
    /// edited status line; empty traces omit their fields.
    pub fn agent_edit_thinking(
        &self,
        room: &str,
        agent_localpart: &str,
        display: &str,
        edit: ThinkingEdit<'_>,
    ) -> Result<(), ChatError> {
        let ThinkingEdit {
            event_id,
            text,
            thinking,
            tool_calls,
        } = edit;
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let agent = self.account(&token, agent_localpart, display)?;
        let txn = format!(
            "{}-{}-{}",
            agent_localpart,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            NOTICES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let mut new_content = json!({ "msgtype": "m.notice", "body": text });
        let mut top = json!({
            "msgtype": "m.notice",
            "body": format!("* {text}"),
            "m.new_content": new_content.clone(),
            "m.relates_to": { "rel_type": "m.replace", "event_id": event_id },
        });
        if !thinking.trim().is_empty() {
            new_content["org.losos.thinking"] = json!(thinking);
            top["org.losos.thinking"] = json!(thinking);
        }
        if !tool_calls.is_empty() {
            let calls = json!(tool_calls);
            new_content["org.losos.tool_calls"] = calls.clone();
            top["org.losos.tool_calls"] = calls;
        }
        if !thinking.trim().is_empty() || !tool_calls.is_empty() {
            top["m.new_content"] = new_content;
        }
        let sent = inner.homeserver.call(
            "PUT",
            &format!(
                "/_matrix/client/v3/rooms/{}/send/m.room.message/{}?user_id={}",
                encode(room),
                encode(&txn),
                encode(&agent)
            ),
            &token,
            Some(&top),
        )?;
        if sent.status != 200 {
            return Err(ChatError::Homeserver {
                status: sent.status,
                errcode: sent.errcode(),
            });
        }
        Ok(())
    }

    /// Matrix `m.typing` for one of the box's own agents, as the bot's
    /// user. The chat shows the bot's typing indicator alongside human
    /// typing, preserving the separate one-line status. Best-effort.
    pub fn agent_typing(
        &self,
        room: &str,
        agent_localpart: &str,
        display: &str,
        typing: bool,
    ) -> Result<(), ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let agent = self.account(&token, agent_localpart, display)?;
        let body = if typing {
            json!({ "typing": true, "timeout": 30_000 })
        } else {
            json!({ "typing": false })
        };
        let sent = inner.homeserver.call(
            "PUT",
            &format!(
                "/_matrix/client/v3/rooms/{}/typing/{}?user_id={}",
                encode(room),
                encode(&agent),
                encode(&agent)
            ),
            &token,
            Some(&body),
        )?;
        if sent.status != 200 {
            return Err(ChatError::Homeserver {
                status: sent.status,
                errcode: sent.errcode(),
            });
        }
        Ok(())
    }

    /// One pull of the application service's own `/sync`: everything on
    /// this box's rooms, since `since`. LosOS Tag's listener cross-reads
    /// it for `@handle`s; when `since` is `None` the homeserver hands the
    /// room list at once and `next_batch` where the live one goes on.
    pub fn sync(&self, since: Option<&str>) -> Result<(String, Value), ChatError> {
        let inner = self.inner()?;
        let token = inner.as_token()?;
        let since = match since {
            Some(since) => format!("&since={}", encode(since)),
            None => String::new(),
        };
        let pulled = inner.homeserver.call(
            "GET",
            &format!("/_matrix/client/v3/sync?set=offline&timeout=0{since}",),
            &token,
            None,
        )?;
        if pulled.status != 200 {
            return Err(ChatError::Homeserver {
                status: pulled.status,
                errcode: pulled.errcode(),
            });
        }
        let next_batch = pulled
            .body
            .get("next_batch")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(ChatError::Homeserver {
                status: 200,
                errcode: "the sync answer names no next_batch".to_string(),
            })?;
        Ok((next_batch, pulled.body))
    }
}

impl Inner {
    fn as_token(&self) -> Result<String, ChatError> {
        match std::fs::read_to_string(&self.config.as_token_file) {
            Ok(t) if !t.trim().is_empty() => Ok(t.trim().to_string()),
            _ => Err(ChatError::NotUp),
        }
    }

    /// Note a device a LosOS Chat page holds, on disk when the box keeps
    /// the list there.
    fn keep_page_device(&self, user_id: &str, device_id: &str) {
        let key = format!("{user_id}\n{device_id}");
        let mut devices = lock(&self.page_devices);
        let set = devices.get_or_insert_with(|| self.read_page_devices());
        if !set.insert(key) {
            return;
        }
        if let Some(path) = &self.config.page_devices {
            let list: Vec<&String> = set.iter().collect();
            let written = serde_json::to_vec(&list)
                .map_err(std::io::Error::other)
                .and_then(|bytes| {
                    let tmp = path.with_extension("tmp");
                    std::fs::write(&tmp, bytes)?;
                    std::fs::rename(&tmp, path)
                });
            if let Err(e) = written {
                tracing::warn!(error = %e, path = %path.display(), "chat page devices not kept");
            }
        }
    }

    fn is_page_device(&self, owner: &Owner) -> bool {
        let key = format!("{}\n{}", owner.user_id, owner.device_id);
        let mut devices = lock(&self.page_devices);
        devices
            .get_or_insert_with(|| self.read_page_devices())
            .contains(&key)
    }

    fn read_page_devices(&self) -> BTreeSet<String> {
        self.config
            .page_devices
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice::<BTreeSet<String>>(&bytes).ok())
            .unwrap_or_default()
    }

    fn remember(&self, token: &str, owner: Owner) {
        let mut owners = lock(&self.owners);
        if owners.len() >= WHOAMI_MAX {
            owners.retain(|_, (_, at)| at.elapsed() < WHOAMI_TTL);
            if owners.len() >= WHOAMI_MAX {
                owners.clear();
            }
        }
        owners.insert(
            crate::boxid::sha256(token.as_bytes()),
            (owner, Instant::now()),
        );
    }

    /// Whose token this is, asking the homeserver when it is not known yet.
    /// `None`: the homeserver does not know the token.
    fn owner_of(&self, token: &str) -> Result<Option<Owner>, ChatError> {
        let key = crate::boxid::sha256(token.as_bytes());
        if let Some((owner, at)) = lock(&self.owners).get(&key) {
            if at.elapsed() < WHOAMI_TTL {
                return Ok(Some(owner.clone()));
            }
        }
        let answer =
            self.homeserver
                .call("GET", "/_matrix/client/v3/account/whoami", token, None)?;
        let field = |k: &str| {
            answer
                .body
                .get(k)
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        let owner = field("user_id")
            .filter(|_| answer.status == 200)
            .map(|user_id| Owner {
                user_id,
                device_id: field("device_id").unwrap_or_default(),
            });
        if let Some(owner) = &owner {
            self.remember(token, owner.clone());
        }
        Ok(owner)
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A device ID a page may ask for again: what a homeserver makes (letters,
/// digits, `-` and `_`), and no more.
fn valid_device_id(d: &str) -> bool {
    (1..=32).contains(&d.len())
        && d.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn clean_device_name(n: &str) -> String {
    n.chars()
        .filter(|c| !c.is_control())
        .take(DEVICE_NAME_MAX)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Percent-encode one path segment or query value.
#[must_use]
/// Whether a request to the homeserver says something others see: a
/// message, a reaction, an edit or a redaction, a room's state, a new room,
/// an invite, a profile change or an upload. A muted person's are refused.
pub fn speaks(method: &str, url: &str) -> bool {
    if method.eq_ignore_ascii_case("GET") || method.eq_ignore_ascii_case("HEAD") {
        return false;
    }
    let path = url.split('?').next().unwrap_or(url);
    ["/send/", "/state/", "/redact/", "/invite", "/profile/"]
        .iter()
        .any(|p| path.contains(p))
        || path.ends_with("/createRoom")
        || (path.contains("/media/") && path.contains("/upload"))
}

/// The steps of signing in to the homeserver, which an app makes before it
/// has a token: the versions, the login flows and the login itself (a
/// single sign-on login token, the only kind the homeserver takes from an
/// app), and the single sign-on addresses the browser passes through.
pub fn signs_in(method: &str, url: &str) -> bool {
    let path = url::Url::parse(url)
        .map(|u| u.path().to_string())
        .unwrap_or_else(|_| url.split('?').next().unwrap_or(url).to_string());
    let get = method.eq_ignore_ascii_case("GET") || method.eq_ignore_ascii_case("HEAD");
    let post = method.eq_ignore_ascii_case("POST");
    let login = ["/_matrix/client/r0/login", "/_matrix/client/v3/login"];
    (path == "/_matrix/client/versions" && get)
        || (login.contains(&path.as_str()) && (get || post))
        || (get
            && login.iter().any(|l| {
                path.strip_prefix(l)
                    .is_some_and(|rest| rest == "/cas/ticket" || rest.starts_with("/sso/redirect"))
            }))
}

/// Text for an XML element: the five characters XML gives meaning escaped.
fn xml_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// A chat report's `ref`: `<room ID>/<event ID>`. Room IDs and event IDs
/// never hold a slash, so the first one splits them.
pub fn event_ref(reference: &str) -> Option<(&str, &str)> {
    let (room, event) = reference.split_once('/')?;
    (room.starts_with('!') && room.contains(':') && event.starts_with('$') && !event.contains('/'))
        .then_some((room, event))
}

pub fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The Matrix token of a request: the `Authorization: Bearer` header, or
/// the deprecated `access_token` query parameter of its original URL.
#[must_use]
pub fn token_of(authorization: Option<&str>, original_url: &str) -> Option<String> {
    if let Some(t) = authorization.and_then(|h| {
        h.strip_prefix("Bearer ")
            .or_else(|| h.strip_prefix("bearer "))
    }) {
        return Some(t.trim().to_string());
    }
    let query = original_url.split_once('?')?.1;
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == "access_token")
        .map(|(_, v)| v.to_string())
}

// ── The two servers on loopback ───────────────────────────────────────────

/// A status, its headers and the body, as one exchange returned them.
type Raw = (u16, Vec<(String, String)>, Vec<u8>);

/// One HTTP/1.0 exchange with a server on loopback.
fn exchange(addr: &str, request: &[u8]) -> Result<Raw, ChatError> {
    use std::net::{TcpStream, ToSocketAddrs};
    const MAX_BYTES: u64 = 8 * 1024 * 1024;
    let to = addr
        .to_socket_addrs()
        .ok()
        .and_then(|mut a| a.next())
        .ok_or(ChatError::NotUp)?;
    let mut stream =
        TcpStream::connect_timeout(&to, Duration::from_secs(3)).map_err(|_| ChatError::NotUp)?;
    let io = |e: std::io::Error| {
        tracing::warn!(error = %e, %addr, "loopback exchange failed");
        ChatError::NotUp
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .map_err(io)?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(io)?;
    stream.write_all(request).map_err(io)?;
    let mut raw = Vec::new();
    (&mut stream)
        .take(MAX_BYTES)
        .read_to_end(&mut raw)
        .map_err(io)?;
    let status = crate::signin::status_code(&raw).ok_or(ChatError::NotUp)?;
    let at = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or(ChatError::NotUp)?;
    let head = String::from_utf8_lossy(&raw[..at]);
    let headers = head
        .lines()
        .skip(1)
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect();
    Ok((status, headers, raw[at + 4..].to_vec()))
}

/// A header value that cannot break the request it goes into.
fn header_safe(v: &str) -> bool {
    !v.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0)
}

/// Synapse on loopback.
pub struct Loopback(pub String);

impl Homeserver for Loopback {
    fn call(
        &self,
        method: &str,
        path: &str,
        token: &str,
        body: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        if !header_safe(path) || !header_safe(token) || path.contains(' ') {
            return Err(ChatError::NotForYou(
                "not a request lososd sends".to_string(),
            ));
        }
        let body = body.map(Value::to_string).unwrap_or_default();
        let mut req = format!(
            "{method} {path} HTTP/1.0\r\nHost: {}\r\nAccept: application/json\r\nContent-Length: {}\r\n",
            self.0,
            body.len()
        );
        if !token.is_empty() {
            req.push_str(&format!("Authorization: Bearer {token}\r\n"));
        }
        if !body.is_empty() {
            req.push_str("Content-Type: application/json\r\n");
        }
        req.push_str("\r\n");
        req.push_str(&body);
        let (status, headers, raw) = exchange(&self.0, req.as_bytes())?;
        Ok(Reply {
            status,
            headers,
            body: serde_json::from_slice(&raw).unwrap_or(Value::Null),
        })
    }
}

/// LosOS Login (Authelia) on loopback, asked the question nginx asks it
/// before every `/api/` request.
pub struct Authelia(pub String);

impl LoginGate for Authelia {
    fn ask(&self, asked: &Asked) -> Result<Option<(String, Vec<String>)>, ChatError> {
        let cookie = asked.cookie.as_deref().unwrap_or("");
        for v in [
            cookie,
            &asked.original_url,
            &asked.original_method,
            &asked.forwarded_for,
        ] {
            if !header_safe(v) {
                return Ok(None);
            }
        }
        let req = format!(
            "GET /auth/api/authz/auth-request HTTP/1.0\r\nHost: {}\r\nCookie: {cookie}\r\n\
             X-Original-URL: {}\r\nX-Original-Method: {}\r\nX-Forwarded-For: {}\r\n\r\n",
            self.0, asked.original_url, asked.original_method, asked.forwarded_for
        );
        let (status, headers, _) = exchange(&self.0, req.as_bytes())?;
        let reply = Reply {
            status,
            headers,
            body: Value::Null,
        };
        if !(200..300).contains(&status) {
            tracing::debug!(status, "LosOS Login turned a chat request away");
            return Ok(None);
        }
        let Some(name) = reply.header("remote-user").filter(|n| !n.is_empty()) else {
            tracing::debug!(status, "LosOS Login named nobody for a chat request");
            return Ok(None);
        };
        let groups = reply
            .header("remote-groups")
            .unwrap_or("")
            .split(',')
            .map(|g| g.trim().to_string())
            .filter(|g| !g.is_empty())
            .collect();
        Ok(Some((name.to_string(), groups)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// A homeserver in memory: accounts, devices and tokens, enough of the
    /// client API for lososd's calls.
    #[derive(Default)]
    struct Fake {
        state: Mutex<FakeState>,
    }

    #[derive(Default)]
    struct FakeState {
        accounts: HashMap<String, String>,
        /// token -> (user, device)
        tokens: HashMap<String, (String, String)>,
        events: HashMap<String, Value>,
        hidden: Vec<String>,
        calls: Vec<String>,
        next: u32,
        down: bool,
    }

    const AS: &str = "as-token";
    const SERVER: &str = "mattbox.local";

    impl Homeserver for Arc<Fake> {
        fn call(
            &self,
            method: &str,
            path: &str,
            token: &str,
            body: Option<&Value>,
        ) -> Result<Reply, ChatError> {
            let mut s = self.state.lock().unwrap();
            if s.down {
                return Err(ChatError::NotUp);
            }
            s.calls.push(format!("{method} {path}"));
            let ok = |body: Value| {
                Ok(Reply {
                    status: 200,
                    headers: vec![],
                    body,
                })
            };
            let no = |status: u16, code: &str| {
                Ok(Reply {
                    status,
                    headers: vec![],
                    body: json!({ "errcode": code }),
                })
            };
            let body = body.cloned().unwrap_or(Value::Null);
            let route = path.split('?').next().unwrap();
            match (method, route) {
                ("GET", "/_matrix/client/versions") => ok(json!({"versions": ["v1.2"]})),
                ("POST", "/_matrix/client/v3/register") => {
                    assert_eq!(token, AS);
                    let name = body["username"].as_str().unwrap().to_string();
                    if s.accounts.contains_key(&name) {
                        return no(400, "M_USER_IN_USE");
                    }
                    s.accounts.insert(name.clone(), String::new());
                    ok(json!({ "user_id": format!("@{name}:{SERVER}") }))
                }
                ("POST", "/_matrix/client/v3/login") => {
                    assert_eq!(token, AS);
                    let name = body["identifier"]["user"].as_str().unwrap().to_string();
                    if !s.accounts.contains_key(&name) {
                        return no(403, "M_FORBIDDEN");
                    }
                    s.next += 1;
                    let device = body["device_id"]
                        .as_str()
                        .map(str::to_string)
                        .unwrap_or_else(|| format!("DEV{}", s.next));
                    let t = format!("tok{}", s.next);
                    let user = format!("@{name}:{SERVER}");
                    s.tokens.insert(t.clone(), (user.clone(), device.clone()));
                    ok(json!({ "user_id": user, "access_token": t, "device_id": device }))
                }
                ("POST", "/_matrix/client/v3/logout/all") => {
                    let Some((user, _)) = s.tokens.get(token).cloned() else {
                        return no(401, "M_UNKNOWN_TOKEN");
                    };
                    s.tokens.retain(|_, (u, _)| *u != user);
                    ok(json!({}))
                }
                ("GET", "/_matrix/client/v3/account/whoami") => match s.tokens.get(token) {
                    Some((user, device)) => ok(json!({ "user_id": user, "device_id": device })),
                    None => no(401, "M_UNKNOWN_TOKEN"),
                },
                (_, p) if p.contains("/displayname") => {
                    let name = p.split('/').nth(5).unwrap().to_string();
                    let name = name.replace("%40", "@").replace("%3A", ":");
                    let local = name
                        .trim_start_matches('@')
                        .split(':')
                        .next()
                        .unwrap()
                        .to_string();
                    if method == "PUT" {
                        let dn = body["displayname"].as_str().unwrap().to_string();
                        s.accounts.insert(local, dn);
                        ok(json!({}))
                    } else {
                        ok(
                            json!({ "displayname": s.accounts.get(&local).cloned().unwrap_or_default() }),
                        )
                    }
                }
                ("POST", p) if p.ends_with("/openid/request_token") => {
                    assert_eq!(token, AS);
                    let user = path
                        .split("user_id=")
                        .nth(1)
                        .unwrap()
                        .replace("%40", "@")
                        .replace("%3A", ":");
                    assert!(p.contains(&user.replace('@', "%40").replace(':', "%3A")));
                    ok(
                        json!({ "access_token": format!("openid-{user}"), "token_type": "Bearer",
                               "matrix_server_name": SERVER, "expires_in": 3600 }),
                    )
                }
                ("POST", "/_matrix/client/v3/createRoom") => {
                    assert_eq!(token, AS);
                    s.next += 1;
                    let room = format!("!room{}:{SERVER}", s.next);
                    s.events
                        .insert(room.clone(), json!({ "as": path, "body": body }));
                    ok(json!({ "room_id": room }))
                }
                ("POST", p) if p.ends_with("/join") => ok(json!({ "joined": path })),
                ("PUT", p) if p.contains("/send/m.room.message/") => {
                    let n = s.calls.len();
                    s.events
                        .insert(format!("sent{n}"), json!({ "path": path, "body": body }));
                    ok(json!({ "event_id": "$sent" }))
                }
                ("GET", p) if p.contains("/event/") => {
                    if !s.tokens.contains_key(token) {
                        return no(401, "M_UNKNOWN_TOKEN");
                    }
                    let id = p.rsplit('/').next().unwrap().replace("%24", "$");
                    if s.hidden.contains(&id) {
                        return no(404, "M_NOT_FOUND");
                    }
                    match s.events.get(&id) {
                        Some(e) => ok(e.clone()),
                        None => no(404, "M_NOT_FOUND"),
                    }
                }
                _ => no(404, "M_UNRECOGNIZED"),
            }
        }
    }

    struct Gate(Mutex<Option<(String, Vec<String>)>>);
    impl LoginGate for Arc<Gate> {
        fn ask(&self, _: &Asked) -> Result<Option<(String, Vec<String>)>, ChatError> {
            Ok(self.0.lock().unwrap().clone())
        }
    }

    /// A LosOS Login that takes its time and counts the questions.
    struct Slow(std::sync::atomic::AtomicUsize);
    impl LoginGate for Slow {
        fn ask(&self, _: &Asked) -> Result<Option<(String, Vec<String>)>, ChatError> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(300));
            Ok(Some(("eva".into(), vec![])))
        }
    }

    #[test]
    fn requests_at_once_share_one_question_and_none_is_kept() {
        let gate = Slow(std::sync::atomic::AtomicUsize::new(0));
        let flights = Flights::default();
        let mut cookie = asked();
        cookie.cookie = Some("authelia_session=a".into());
        std::thread::scope(|s| {
            let answers: Vec<_> = (0..8)
                .map(|_| s.spawn(|| flights.ask(&gate, &cookie).unwrap()))
                .collect();
            for a in answers {
                assert_eq!(a.join().unwrap(), Some(("eva".into(), vec![])));
            }
        });
        assert_eq!(gate.0.load(std::sync::atomic::Ordering::SeqCst), 1);
        // The next request asks again: a sign-out in between counts.
        flights.ask(&gate, &cookie).unwrap();
        assert_eq!(gate.0.load(std::sync::atomic::Ordering::SeqCst), 2);
        // Another cookie is another question.
        let mut other = cookie.clone();
        other.cookie = Some("authelia_session=b".into());
        flights.ask(&gate, &other).unwrap();
        assert_eq!(gate.0.load(std::sync::atomic::Ordering::SeqCst), 3);
    }

    struct Rig {
        chat: Chat,
        hs: Arc<Fake>,
        gate: Arc<Gate>,
        _dir: assert_fs::TempDir,
        people: crate::people::People,
    }

    fn rig() -> Rig {
        let dir = assert_fs::TempDir::new().unwrap();
        let as_file = dir.path().join("as_token");
        std::fs::write(&as_file, format!("{AS}\n")).unwrap();
        let hs = Arc::new(Fake::default());
        let gate = Arc::new(Gate(Mutex::new(None)));
        let config = Config {
            homeserver: "127.0.0.1:8008".into(),
            server_name: SERVER.into(),
            as_token_file: as_file,
            login: "127.0.0.1:9091".into(),
            federation: false,
            page_devices: Some(dir.path().join("page-devices.json")),
        };
        let chat = Chat::new(config, Box::new(hs.clone()), Box::new(gate.clone()));
        let people = crate::people::People::new(dir.path().join("users.yml"), None);
        Rig {
            chat,
            hs,
            gate,
            _dir: dir,
            people,
        }
    }

    fn person(name: &str, display: &str, groups: &[&str]) -> crate::people::Person {
        crate::people::Person {
            name: name.into(),
            display_name: display.into(),
            groups: groups.iter().map(|g| g.to_string()).collect(),
        }
    }

    fn add(people: &crate::people::People, name: &str) {
        let groups: &[&str] = if name == "matus" {
            &[crate::people::ADMINS]
        } else {
            &[]
        };
        // A fresh password per run: these tests never sign in with it.
        let random = crate::io_backend::random_bytes::<12>().expect("random bytes");
        let hex: String = random.iter().map(|b| format!("{b:02x}")).collect();
        let secret = crate::setup::Secret::new(&hex);
        people
            .add(name, name, "", &secret, groups)
            .expect("person added");
    }

    fn asked() -> Asked {
        Asked {
            cookie: Some("losos_session=abc".into()),
            original_url: "https://mattbox.local/_matrix/client/v3/sync".into(),
            original_method: "GET".into(),
            forwarded_for: "192.168.1.2".into(),
        }
    }

    #[test]
    fn an_openid_token_names_the_person_and_a_held_person_gets_none() {
        let r = rig();
        let t = r.chat.openid(&person("eva", "Eva", &[])).unwrap();
        assert_eq!(t["access_token"], "openid-@eva:mattbox.local");
        assert_eq!(t["matrix_server_name"], SERVER);
        assert_eq!(t["user_id"], "@eva:mattbox.local");
        assert_eq!(t["display_name"], "Eva");
        assert!(matches!(
            r.chat.openid(&person("held", "", &[crate::people::LOCKED])),
            Err(ChatError::NotForYou(_))
        ));
        assert!(matches!(
            Chat::off().openid(&person("eva", "", &[])),
            Err(ChatError::Off)
        ));
    }

    #[test]
    fn a_repository_room_is_made_as_its_owner_with_the_git_account_in_it() {
        let r = rig();
        let room = r
            .chat
            .git_room(
                &person("matus", "Matúš", &["losos-admins"]),
                &RepoRoom {
                    name: "site".into(),
                    url: "https://mattbox.local/repos/notshared/site".into(),
                    public: true,
                },
            )
            .unwrap();
        let s = r.hs.state.lock().unwrap();
        let made = &s.events[&room];
        assert!(made["as"]
            .as_str()
            .unwrap()
            .ends_with("user_id=%40matus%3Amattbox.local"));
        assert_eq!(made["body"]["preset"], "public_chat");
        assert_eq!(
            made["body"]["invite"],
            json!(["@losos-repos:mattbox.local"])
        );
        assert_eq!(
            s.accounts.get("losos-repos").map(String::as_str),
            Some("LosOS Repos")
        );
        assert!(s
            .calls
            .iter()
            .any(|c| c.starts_with("POST /_matrix/client/v3/rooms/")
                && c.ends_with("/join?user_id=%40losos-repos%3Amattbox.local")));
        drop(s);

        r.chat
            .git_notice(
                &room,
                &Notice {
                    text: "hello".into(),
                    html: "<b>hello</b>".into(),
                },
            )
            .unwrap();
        let s = r.hs.state.lock().unwrap();
        let sent = s
            .events
            .iter()
            .find(|(k, _)| k.starts_with("sent"))
            .map(|(_, v)| v)
            .expect("a notice");
        assert_eq!(sent["body"]["msgtype"], "m.notice");
        assert!(sent["path"]
            .as_str()
            .unwrap()
            .ends_with("user_id=%40losos-repos%3Amattbox.local"));
    }

    #[test]
    fn an_agent_edit_replaces_the_message_it_names() {
        let r = rig();
        r.chat
            .agent_edit(
                "!room1:mattbox.local",
                GIT_BOT,
                GIT_BOT_NAME,
                "$line",
                "hello",
            )
            .unwrap();
        let s = r.hs.state.lock().unwrap();
        let sent = s
            .events
            .iter()
            .find(|(k, _)| k.starts_with("sent"))
            .map(|(_, v)| v)
            .expect("an edit");
        // A client that does not understand replacement shows the `* `
        // fallback; the chat reads `m.new_content`.
        assert_eq!(sent["body"]["body"], "* hello");
        assert_eq!(sent["body"]["m.new_content"]["body"], "hello");
        assert_eq!(
            sent["body"]["m.relates_to"],
            json!({ "rel_type": "m.replace", "event_id": "$line" })
        );
    }

    #[test]
    fn an_agent_message_carries_completed_tool_calls() {
        let r = rig();
        let calls = vec![AgentToolCall {
            id: "call-1".into(),
            name: "search_cloud".into(),
            arguments: r#"{"path":"Documents/Holiday","query":"ferry"}"#.into(),
        }];
        r.chat
            .agent_message_thinking(
                "!room1:mattbox.local",
                "tag-losos-tag",
                "LosOS Tag",
                "answer",
                "looked it up",
                &calls,
            )
            .unwrap();
        let s = r.hs.state.lock().unwrap();
        let sent = s
            .events
            .iter()
            .find(|(k, _)| k.starts_with("sent"))
            .map(|(_, v)| v)
            .expect("a notice");
        assert_eq!(sent["body"]["body"], "answer");
        assert_eq!(sent["body"]["org.losos.thinking"], "looked it up");
        assert_eq!(
            sent["body"]["org.losos.tool_calls"],
            json!([{
                "id": "call-1",
                "name": "search_cloud",
                "arguments": r#"{"path":"Documents/Holiday","query":"ferry"}"#
            }])
        );
    }

    #[test]
    fn an_agent_edit_carries_completed_tool_calls_in_both_contents() {
        let r = rig();
        let calls = vec![AgentToolCall {
            id: "call-2".into(),
            name: "read_room".into(),
            arguments: r#"{"room":"Holiday","message":"$q"}"#.into(),
        }];
        r.chat
            .agent_edit_thinking(
                "!room1:mattbox.local",
                "tag-losos-tag",
                "LosOS Tag",
                ThinkingEdit {
                    event_id: "$line",
                    text: "answer",
                    thinking: "looked it up",
                    tool_calls: &calls,
                },
            )
            .unwrap();
        let s = r.hs.state.lock().unwrap();
        let sent = s
            .events
            .iter()
            .find(|(k, _)| k.starts_with("sent"))
            .map(|(_, v)| v)
            .expect("an edit");
        let expected = json!([{
            "id": "call-2",
            "name": "read_room",
            "arguments": r#"{"room":"Holiday","message":"$q"}"#
        }]);
        assert_eq!(sent["body"]["org.losos.tool_calls"], expected);
        assert_eq!(
            sent["body"]["m.new_content"]["org.losos.tool_calls"],
            expected
        );
        assert_eq!(sent["body"]["body"], "* answer");
        assert_eq!(sent["body"]["m.new_content"]["body"], "answer");
    }

    #[test]
    fn no_tool_calls_leave_the_field_off_the_wire() {
        let r = rig();
        r.chat
            .agent_message_thinking(
                "!room1:mattbox.local",
                "tag-losos-tag",
                "LosOS Tag",
                "answer",
                "",
                &[],
            )
            .unwrap();
        let s = r.hs.state.lock().unwrap();
        let sent = s
            .events
            .iter()
            .find(|(k, _)| k.starts_with("sent"))
            .map(|(_, v)| v)
            .expect("a notice");
        assert!(sent["body"].get("org.losos.tool_calls").is_none());
        assert!(sent["body"].get("org.losos.thinking").is_none());
    }

    #[test]
    fn a_first_session_makes_the_account_names_it_and_signs_a_device_in() {
        let r = rig();
        let s = r
            .chat
            .session(
                &person("matus", "Matúš", &["losos-admins"]),
                None,
                Some("Firefox"),
            )
            .unwrap();
        assert_eq!(s.user_id, "@matus:mattbox.local");
        assert!(s.access_token.starts_with("tok"));
        let state = r.hs.state.lock().unwrap();
        assert_eq!(state.accounts["matus"], "Matúš");
        assert!(state.calls.iter().any(|c| c.starts_with(
            "PUT /_matrix/client/v3/profile/%40matus%3Amattbox.local/displayname?user_id="
        )));
    }

    #[test]
    fn a_second_session_keeps_the_account_and_the_device_it_names() {
        let r = rig();
        let p = person("matus", "Matúš", &[]);
        let first = r.chat.session(&p, None, None).unwrap();
        let again = r.chat.session(&p, Some(&first.device_id), None).unwrap();
        assert_eq!(again.device_id, first.device_id);
        assert_ne!(again.access_token, first.access_token);
        // The name had not changed, so it was not set a second time.
        let puts =
            r.hs.state
                .lock()
                .unwrap()
                .calls
                .iter()
                .filter(|c| c.starts_with("PUT "))
                .count();
        assert_eq!(puts, 1);
    }

    #[test]
    fn everyone_on_the_box_gets_an_account_once_and_the_held_are_left_out() {
        let r = rig();
        add(&r.people, "matus");
        add(&r.people, "eva");
        add(&r.people, "jan");
        let mut marks = std::collections::BTreeMap::new();
        marks.insert("jan".to_string(), vec![crate::people::LOCKED]);
        r.people.set_marks(&marks).unwrap();
        let listed = r.chat.people(&r.people.list().unwrap()).unwrap();
        let ids: Vec<&str> = listed.iter().filter_map(|p| p["userId"].as_str()).collect();
        assert_eq!(ids, ["@eva:mattbox.local", "@matus:mattbox.local"]);
        assert_eq!(r.hs.state.lock().unwrap().accounts["eva"], "eva");
        // A second look asks the homeserver nothing new.
        let before = r.hs.state.lock().unwrap().calls.len();
        r.chat.people(&r.people.list().unwrap()).unwrap();
        assert_eq!(r.hs.state.lock().unwrap().calls.len(), before);
    }

    #[test]
    fn a_device_id_that_is_not_one_is_not_passed_on() {
        let r = rig();
        let s = r
            .chat
            .session(&person("eva", "", &[]), Some("../../x\r\nEvil: 1"), None)
            .unwrap();
        assert!(s.device_id.starts_with("DEV"));
        // An empty display name falls back to the sign-in name.
        assert_eq!(r.hs.state.lock().unwrap().accounts["eva"], "eva");
    }

    #[test]
    fn a_held_person_gets_no_chat() {
        let r = rig();
        let err = r
            .chat
            .session(&person("eva", "Eva", &[crate::people::LOCKED]), None, None)
            .unwrap_err();
        assert_eq!(err.status(), 403);
        assert!(r.hs.state.lock().unwrap().calls.is_empty());
    }

    #[test]
    fn chat_off_and_chat_starting_say_so() {
        assert!(matches!(
            Chat::off().session(&person("a", "", &[]), None, None),
            Err(ChatError::Off)
        ));
        assert_eq!(Chat::off().view()["reason"], "off");
        let r = rig();
        r.hs.state.lock().unwrap().down = true;
        assert!(matches!(
            r.chat.session(&person("a", "", &[]), None, None),
            Err(ChatError::NotUp)
        ));
        assert_eq!(r.chat.view()["reason"], "starting");
    }

    #[test]
    fn closing_an_account_signs_every_device_out() {
        let r = rig();
        let p = person("eva", "Eva", &[]);
        let a = r.chat.session(&p, None, None).unwrap();
        let b = r.chat.session(&p, None, None).unwrap();
        let other = r
            .chat
            .session(&person("matus", "M", &[]), None, None)
            .unwrap();
        r.chat.close("eva").unwrap();
        let state = r.hs.state.lock().unwrap();
        assert!(!state.tokens.contains_key(&a.access_token));
        assert!(!state.tokens.contains_key(&b.access_token));
        assert!(state.tokens.contains_key(&other.access_token));
        drop(state);
        // Someone who never used chat has nothing to close.
        r.chat.close("nobody").unwrap();
    }

    #[test]
    fn authorize_wants_a_live_sign_in_of_the_token_s_own_person() {
        let r = rig();
        add(&r.people, "eva");
        add(&r.people, "matus");
        let eva = r
            .chat
            .session(&person("eva", "Eva", &[]), None, None)
            .unwrap();
        let matus = r
            .chat
            .session(&person("matus", "M", &[]), None, None)
            .unwrap();

        // No cookie, or LosOS Login does not know it: sign in.
        let mut no_cookie = asked();
        no_cookie.cookie = None;
        assert_eq!(
            r.chat
                .authorize(&r.people, &no_cookie, Some(&eva.access_token), &|_| false)
                .unwrap(),
            Verdict::SignIn
        );
        assert_eq!(
            r.chat
                .authorize(&r.people, &asked(), Some(&eva.access_token), &|_| false)
                .unwrap(),
            Verdict::SignIn
        );

        *r.gate.0.lock().unwrap() = Some(("eva".into(), vec![]));
        assert_eq!(
            r.chat
                .authorize(&r.people, &asked(), Some(&eva.access_token), &|_| false)
                .unwrap(),
            Verdict::Allow
        );
        // No token at all (the versions, a login flow): the sign-in is enough.
        assert_eq!(
            r.chat
                .authorize(&r.people, &asked(), None, &|_| false)
                .unwrap(),
            Verdict::Allow
        );
        // Someone else's token in Eva's browser.
        assert_eq!(
            r.chat
                .authorize(&r.people, &asked(), Some(&matus.access_token), &|_| false)
                .unwrap(),
            Verdict::Refuse
        );
        // A token the homeserver forgot goes on, so it can say so itself.
        assert_eq!(
            r.chat
                .authorize(&r.people, &asked(), Some("stale"), &|_| false)
                .unwrap(),
            Verdict::Allow
        );

        // Muted: she keeps reading, and nothing she says reaches a room.
        let mut say = asked();
        say.original_method = "PUT".into();
        say.original_url =
            "https://mattbox.local/_matrix/client/v3/rooms/!r:mattbox/send/m.room.message/1".into();
        let muted = |name: &str| name == "eva";
        assert_eq!(
            r.chat
                .authorize(&r.people, &asked(), Some(&eva.access_token), &muted)
                .unwrap(),
            Verdict::Allow
        );
        assert_eq!(
            r.chat
                .authorize(&r.people, &say, Some(&eva.access_token), &muted)
                .unwrap(),
            Verdict::Refuse
        );
        assert_eq!(
            r.chat
                .authorize(&r.people, &say, Some(&eva.access_token), &|_| false)
                .unwrap(),
            Verdict::Allow
        );

        // Held to her own account.
        *r.gate.0.lock().unwrap() = Some(("eva".into(), vec![crate::people::LOCKED.into()]));
        assert_eq!(
            r.chat
                .authorize(&r.people, &asked(), Some(&eva.access_token), &|_| false)
                .unwrap(),
            Verdict::Refuse
        );

        // Removed from the box while LosOS Login still had her session.
        *r.gate.0.lock().unwrap() = Some(("eva".into(), vec![]));
        r.people.remove("eva", Some("matus")).unwrap();
        assert_eq!(
            r.chat
                .authorize(&r.people, &asked(), Some(&eva.access_token), &|_| false)
                .unwrap(),
            Verdict::SignIn
        );
    }

    /// A token Synapse gave another Matrix app (single sign-on), not one of
    /// lososd's page sessions.
    fn app_token(r: &Rig, name: &str) -> String {
        let mut s = r.hs.state.lock().unwrap();
        s.next += 1;
        let n = s.next;
        let t = format!("app{n}");
        s.tokens
            .insert(t.clone(), (format!("@{name}:{SERVER}"), format!("APP{n}")));
        t
    }

    #[test]
    fn another_matrix_app_needs_only_its_token_and_a_live_person() {
        let r = rig();
        add(&r.people, "eva");
        add(&r.people, "matus");
        let page = r
            .chat
            .session(&person("eva", "Eva", &[]), None, None)
            .unwrap();
        let app = app_token(&r, "eva");
        let mut none = asked();
        none.cookie = None;
        let ask = |a: &Asked, t: Option<&str>, muted: &dyn Fn(&str) -> bool| {
            r.chat.authorize(&r.people, a, t, muted).unwrap()
        };

        assert_eq!(ask(&none, Some(&app), &|_| false), Verdict::Allow);
        // The page's own device still wants LosOS Login.
        assert_eq!(
            ask(&none, Some(&page.access_token), &|_| false),
            Verdict::SignIn
        );
        // Unknown tokens reach the homeserver, which says so itself.
        assert_eq!(ask(&none, Some("stale"), &|_| false), Verdict::Allow);
        // No token: the steps of signing in, nothing else.
        assert_eq!(ask(&none, None, &|_| false), Verdict::SignIn);
        for (method, url) in [
            ("GET", "https://mattbox.local/_matrix/client/versions"),
            ("GET", "https://mattbox.local/_matrix/client/v3/login"),
            ("POST", "https://mattbox.local/_matrix/client/v3/login"),
            (
                "GET",
                "https://mattbox.local/_matrix/client/r0/login/cas/ticket?ticket=x",
            ),
            (
                "GET",
                "https://mattbox.local/_matrix/client/v3/login/sso/redirect/cas?redirectUrl=x",
            ),
        ] {
            let mut a = none.clone();
            a.original_method = method.into();
            a.original_url = url.into();
            assert_eq!(ask(&a, None, &|_| false), Verdict::Allow, "{method} {url}");
        }
        let mut register = none.clone();
        register.original_method = "POST".into();
        register.original_url = "https://mattbox.local/_matrix/client/v3/register".into();
        assert_eq!(ask(&register, None, &|_| false), Verdict::SignIn);

        // Muted: reads, never speaks.
        let mut say = none.clone();
        say.original_method = "PUT".into();
        say.original_url =
            "https://mattbox.local/_matrix/client/v3/rooms/!r:mattbox/send/m.room.message/1".into();
        assert_eq!(ask(&say, Some(&app), &|n| n == "eva"), Verdict::Refuse);
        assert_eq!(ask(&none, Some(&app), &|n| n == "eva"), Verdict::Allow);

        // Held, then removed.
        r.people.ensure_group("eva", crate::people::LOCKED).unwrap();
        assert_eq!(ask(&none, Some(&app), &|_| false), Verdict::Refuse);
        r.people.remove("eva", Some("matus")).unwrap();
        assert_eq!(ask(&none, Some(&app), &|_| false), Verdict::Refuse);
    }

    #[test]
    fn page_devices_are_kept_across_a_restart() {
        let r = rig();
        add(&r.people, "eva");
        let page = r
            .chat
            .session(&person("eva", "Eva", &[]), None, None)
            .unwrap();
        let config = Config {
            homeserver: "127.0.0.1:8008".into(),
            server_name: SERVER.into(),
            as_token_file: r._dir.path().join("as_token"),
            login: "127.0.0.1:9091".into(),
            federation: false,
            page_devices: Some(r._dir.path().join("page-devices.json")),
        };
        let again = Chat::new(config, Box::new(r.hs.clone()), Box::new(r.gate.clone()));
        let mut none = asked();
        none.cookie = None;
        assert_eq!(
            again
                .authorize(&r.people, &none, Some(&page.access_token), &|_| false)
                .unwrap(),
            Verdict::SignIn
        );
    }

    #[test]
    fn a_single_sign_on_ticket_opens_one_sign_in_for_its_app() {
        let r = rig();
        add(&r.people, "eva");
        let eva = person("eva", "Eva <&>", &[]);
        let app = "https://app.example/#/login?x=1&y=2";
        let next = r.chat.sso_ticket(&eva, app).unwrap();
        let next = url::Url::parse(&format!("https://{SERVER}{next}")).unwrap();
        assert_eq!(next.path(), "/_matrix/client/r0/login/cas/ticket");
        let arg = |k: &str| {
            next.query_pairs()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.into_owned())
                .unwrap()
        };
        assert_eq!(arg("redirectUrl"), app);
        let ticket = arg("ticket");
        // The account is there before Synapse maps the name to it.
        assert!(r.hs.state.lock().unwrap().accounts.contains_key("eva"));

        // Synapse's service: its ticket address with the app's redirect,
        // encoded its own way (Python's urlencode).
        let service = format!(
            "https://{SERVER}/_matrix/client/r0/login/cas/ticket?redirectUrl=https%3A%2F%2Fapp.example%2F%23%2Flogin%3Fx%3D1%26y%3D2"
        );
        let wrong = service.replace("app.example", "evil.example");
        assert!(r
            .chat
            .cas_validate(&ticket, &wrong)
            .unwrap()
            .contains("INVALID_SERVICE"));
        // A refused check spends the ticket too.
        assert!(r
            .chat
            .cas_validate(&ticket, &service)
            .unwrap()
            .contains("INVALID_TICKET"));

        let ticket = arg_of(&r.chat.sso_ticket(&eva, app).unwrap(), "ticket");
        let yes = r.chat.cas_validate(&ticket, &service).unwrap();
        assert!(yes.contains("<cas:user>eva</cas:user>"), "{yes}");
        assert!(
            yes.contains("<cas:displayname>Eva &lt;&amp;&gt;</cas:displayname>"),
            "{yes}"
        );
        assert!(r
            .chat
            .cas_validate(&ticket, &service)
            .unwrap()
            .contains("INVALID_TICKET"));
        assert!(r
            .chat
            .cas_validate("ST-nothing", &service)
            .unwrap()
            .contains("INVALID_TICKET"));

        // Held: no ticket.
        assert!(r
            .chat
            .sso_ticket(&person("eva", "Eva", &[crate::people::LOCKED]), app)
            .is_err());
        assert!(r.chat.sso_ticket(&eva, "").is_err());
    }

    fn arg_of(next: &str, k: &str) -> String {
        url::Url::parse(&format!("https://{SERVER}{next}"))
            .unwrap()
            .query_pairs()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.into_owned())
            .unwrap()
    }

    #[test]
    fn what_a_muted_person_may_not_send() {
        let base = "/_matrix/client/v3/rooms/!r:mattbox";
        for (method, url) in [
            ("PUT", format!("{base}/send/m.room.message/7")),
            ("PUT", format!("{base}/send/m.reaction/8")),
            ("PUT", format!("{base}/state/m.room.topic/")),
            ("PUT", format!("{base}/redact/$e/9")),
            ("POST", format!("{base}/invite")),
            ("POST", "/_matrix/client/v3/createRoom".to_string()),
            (
                "PUT",
                "/_matrix/client/v3/profile/@eva:mattbox/displayname".to_string(),
            ),
            (
                "POST",
                "/_matrix/media/v3/upload?filename=a.png".to_string(),
            ),
        ] {
            assert!(speaks(method, &url), "{method} {url}");
        }
        for (method, url) in [
            ("GET", format!("{base}/messages")),
            ("GET", "/_matrix/client/v3/sync".to_string()),
            ("POST", format!("{base}/receipt/m.read/$e")),
            ("POST", format!("{base}/read_markers")),
            ("PUT", format!("{base}/typing/@eva:mattbox")),
            ("POST", "/_matrix/client/v3/keys/upload".to_string()),
        ] {
            // Key uploads keep encryption working; typing says nothing.
            assert!(!speaks(method, &url), "{method} {url}");
        }
    }

    #[test]
    fn a_chat_report_names_its_room_and_event() {
        assert_eq!(
            event_ref("!abc:mattbox/$ev_1-x"),
            Some(("!abc:mattbox", "$ev_1-x"))
        );
        assert_eq!(event_ref("$ev"), None);
        assert_eq!(event_ref("!abc:mattbox/ev"), None);
        assert_eq!(event_ref("abc/$ev"), None);
        assert_eq!(event_ref("!abc:mattbox/$a/b"), None);
    }

    #[test]
    fn tokens_are_read_from_the_header_or_the_old_query_parameter() {
        assert_eq!(token_of(Some("Bearer abc"), "/x").as_deref(), Some("abc"));
        assert_eq!(
            token_of(
                None,
                "https://h/_matrix/media/v3/download/a/b?access_token=xyz&x=1"
            )
            .as_deref(),
            Some("xyz")
        );
        assert_eq!(token_of(Some("Basic Zm9v"), "/x"), None);
        assert_eq!(token_of(None, "/x"), None);
    }

    #[test]
    fn encoding_keeps_only_unreserved_bytes() {
        assert_eq!(encode("@matus:mattbox.local"), "%40matus%3Amattbox.local");
        assert_eq!(encode("!abc:h"), "%21abc%3Ah");
        assert_eq!(encode("$ev/../x"), "%24ev%2F..%2Fx");
    }
}
