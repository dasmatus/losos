//! The MCP registry: which servers this box trusts, and the small client
//! that speaks JSON-RPC to them.
//!
//! A tag cannot call a tool nobody registered. `McpEntry` is the whole of
//! what persists: a slug, a display, one transport, an enabled bit and an
//! owner. No secret ever lives here — a command's arguments are literal
//! arguments, never a token, and an HTTP url carries no userinfo. Secrets
//! a server needs come from its own credentials; this file is readable by
//! anyone who can read `tag.json`.
//!
//! The registry file is a sibling of `tag.json`
//! (`/var/lib/losos/tag/mcps.json`, or `$LOSOS_TAG_MCPS_FILE`). It is an
//! allowlist, not an invitation: only entries that pass [`McpEntry::checked`]
//! are loaded, and only enabled entries whose slug an assistant names are
//! dispatched. A malformed file loads empty rather than failing a turn.
//!
//! # The two transports
//!
//! * `stdio` runs a local command with a cleared environment, literal
//!   arguments and no shell. It speaks newline-delimited JSON-RPC 2.0:
//!   `initialize`, `notifications/initialized`, then the method.
//! * `http` posts JSON-RPC to a remote MCP server. A hostile catalog entry
//!   must not be able to reach the box's LAN, so link-local, private,
//!   unspecified and other non-routable addresses are refused at
//!   registration and again after DNS resolution, and the address is
//!   pinned for the request. A literal loopback url is the exception:
//!   the store's quadlets publish their MCP endpoints on `127.0.0.1` /
//!   `[::1]`, and registration is the explicit grant that makes reaching
//!   them safe. A public hostname that *resolves* to loopback is still
//!   refused, so DNS cannot turn a remote entry into one. The answer is
//!   size-capped and never rendered as HTML.
//!
//! The store backend owns the installed-records file; [`store_installed`]
//! reads it tolerantly and never writes it.

use std::io::{BufRead, BufReader, Write};
use std::net::{IpAddr, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::tag::EVERYONE;

/// Where the registry lives unless the environment moves it.
pub const DEFAULT_FILE: &str = "/var/lib/losos/tag/mcps.json";
/// `LOSOS_TAG_MCPS_FILE`; the sibling of `LOSOS_TAG_FILE` in production.
pub const FILE_ENV: &str = "LOSOS_TAG_MCPS_FILE";

/// How many entries one box carries.
pub const MAX_ENTRIES: usize = 64;
/// The longest display or owner, in characters.
pub const MAX_LABEL_CHARS: usize = 64;
/// The longest command path and URL.
pub const MAX_COMMAND_CHARS: usize = 256;
pub const MAX_URL_CHARS: usize = 512;
/// Literal arguments of a stdio server: count and length.
pub const MAX_ARGS: usize = 16;
pub const MAX_ARG_CHARS: usize = 256;

/// Bare names a store manifest may use instead of an absolute path. The
/// store's stdio MCPs are `socat - UNIX-CONNECT:<socket>`; a shell is
/// never started and PATH is cleared to `/usr/bin:/bin` at launch.
pub const SAFE_BARE_COMMANDS: [&str; 2] = ["socat", "losos-mcp"];

/// MCP 2024-11-05, the version the box's own servers speak.
pub const PROTOCOL_VERSION: &str = "2024-11-05";
/// A response larger than this is a broken server, not material for a turn.
pub const MAX_RESPONSE_BYTES: usize = 256 * 1024;
/// One JSON-RPC line from a stdio server.
pub const MAX_LINE_BYTES: usize = 64 * 1024;
/// How long one JSON-RPC call waits.
pub const IO_TIMEOUT_MS: u64 = 15_000;
/// How much of a tool's text goes back into the chat.
pub const MAX_TOOL_TEXT_CHARS: usize = 8_000;

/// One transport: a local command or a remote endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Transport {
    /// A local command, started with no environment and literal args.
    Stdio { command: String, args: Vec<String> },
    /// A remote JSON-RPC endpoint: a public host, or a validated
    /// loopback literal published by the store's own MCP quadlets.
    Http { url: String },
}

/// One registered MCP server. No secrets, by construction and by
/// [`McpEntry::checked`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpEntry {
    /// The slug an assistant names and the tool namespace uses.
    pub slug: String,
    /// The name people see.
    pub display: String,
    /// How the box reaches it.
    pub transport: Transport,
    /// A disabled entry is never advertised or called.
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Who registered it; [`EVERYONE`] is the box's own.
    #[serde(default)]
    pub owner: String,
}

fn yes() -> bool {
    true
}

impl McpEntry {
    /// Refuse anything that cannot be safely registered: a bad slug, a
    /// shell-shaped argument, a credential in the entry, an unlisted
    /// command, or a url that could reach the box's LAN. A literal
    /// loopback url is allowed for the store's own MCP endpoints.
    pub fn checked(&self) -> Result<(), String> {
        crate::tag::validate_slug(&self.slug, "an MCP's slug")?;
        if self.display.trim().is_empty()
            || self.display.chars().count() > MAX_LABEL_CHARS
        {
            return Err(format!(
                "an MCP shows one name, at most {MAX_LABEL_CHARS} characters"
            ));
        }
        if self.owner.is_empty() || self.owner.chars().count() > MAX_LABEL_CHARS {
            return Err("an MCP has a maker".into());
        }
        match &self.transport {
            Transport::Stdio { command, args } => {
                let bare = SAFE_BARE_COMMANDS.contains(&command.as_str())
                    && command
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
                if command.is_empty()
                    || command.chars().count() > MAX_COMMAND_CHARS
                    || !(command.starts_with('/') || bare)
                    || has_control(command)
                {
                    return Err("a local MCP is an absolute path or a known command".into());
                }
                if args.len() > MAX_ARGS {
                    return Err(format!("a local MCP takes at most {MAX_ARGS} arguments"));
                }
                for arg in args {
                    if arg.chars().count() > MAX_ARG_CHARS || has_control(arg) {
                        return Err("an MCP argument has no control characters".into());
                    }
                    if secretish(arg) {
                        return Err("an MCP entry carries no tokens or passwords".into());
                    }
                }
            }
            Transport::Http { url } => validate_http_url(url)?,
        }
        Ok(())
    }

    /// Whether `who` may change or remove this entry.
    pub fn editable_by(&self, who: &str, admin: bool) -> bool {
        admin || self.owner == who || self.owner == EVERYONE && admin
    }
}

/// Strictly a string check: control characters are never material.
pub fn has_control(s: &str) -> bool {
    s.chars().any(char::is_control)
}

/// Strings that look like a credential, refused in a persisted entry.
/// A server that needs a secret reads it from its own credential file.
pub fn secretish(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    [
        "token=", "password=", "passwd=", "secret=", "api_key=", "apikey=", "--token",
        "--password", "--api-key", "bearer ", "private_key=",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
        || lower.contains('@') && lower.contains("://")
}

/// An address a remote MCP must not reach: the box's LAN, link-local
/// metadata, an unspecified address, or anything else not routable.
/// Loopback is deliberately *not* here: the store's own MCPs publish
/// loopback endpoints, and a registered entry is an explicit grant.
pub fn blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_multicast()
                || v4.is_broadcast()
                || v4.is_documentation()
                // 100.64.0.0/10, the shared address space.
                || (v4.octets()[0] == 100 && (v4.octets()[1] & 0xc0) == 64)
                || v4.octets()[0] == 0
        }
        IpAddr::V6(v6) => {
            v6.is_unspecified()
                || v6.is_multicast()
                || {
                    let segments = v6.segments();
                    // fc00::/7 unique-local, fe80::/10 link-local.
                    (segments[0] & 0xfe00) == 0xfc00
                        || (segments[0] & 0xffc0) == 0xfe80
                }
        }
    }
}

/// A loopback literal the store's quadlets may publish. Only a literal,
/// never a hostname that resolves there later.
pub fn loopback_literal(host: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    let bare = lower.trim_start_matches('[').trim_end_matches(']');
    lower == "localhost" || bare.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Validate a persisted HTTP url. Scheme, shape and literal addresses
/// only: no network here, so registration works on an offline box.
/// [`resolve_public`] repeats the address check at call time.
pub fn validate_http_url(raw: &str) -> Result<(), String> {
    if raw.chars().count() > MAX_URL_CHARS || raw.trim() != raw || has_control(raw) {
        return Err("an MCP url is one short control-free string".into());
    }
    let url = url::Url::parse(raw).map_err(|e| format!("an MCP url is not a url: {e}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("an MCP url is http or https".into());
    }
    if url.username() != "" || url.password().is_some() {
        return Err("an MCP url carries no credentials".into());
    }
    if url.fragment().is_some() {
        return Err("an MCP url carries no fragment".into());
    }
    let host = url.host_str().unwrap_or("");
    if host.is_empty() {
        return Err("an MCP url names a host".into());
    }
    let lower = host.to_ascii_lowercase();
    if lower.ends_with(".localhost")
        || [".local", ".internal", ".lan", ".home", ".arpa"]
            .iter()
            .any(|suffix| lower.ends_with(suffix))
    {
        return Err("an MCP url does not name a box on the LAN".into());
    }
    let literal = lower.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = literal.parse::<IpAddr>() {
        if blocked_ip(ip) {
            return Err("an MCP url does not name a private or non-routable address".into());
        }
        // A literal loopback is the store's own MCP, explicitly
        // registered; a hostname that resolves there is refused below.
    } else {
        let ok = host.len() <= 253
            && host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
            && !host.starts_with('.')
            && !host.ends_with('.')
            && !host.contains("..");
        if !ok {
            return Err("an MCP url names one plain host".into());
        }
    }
    Ok(())
}

/// The pin for an outgoing request: `host:port:ip`. DNS is resolved here
/// and checked again, because the registration check saw only literals.
/// A literal loopback host may only resolve to loopback; a public host may
/// not resolve to loopback or a private address. Pinning keeps curl from
/// resolving a second, different address.
pub fn resolve_public(url: &str) -> Result<String, String> {
    validate_http_url(url)?;
    let url = url::Url::parse(url).map_err(|e| format!("an MCP url is not a url: {e}"))?;
    let host = url.host_str().unwrap_or("");
    // `Url::host_str` keeps IPv6 brackets; socket resolution and curl's
    // `--resolve` both need them removed for the lookup.
    let host_key = host.trim_start_matches('[').trim_end_matches(']');
    let port = url
        .port_or_known_default()
        .ok_or_else(|| "an MCP url has no port".to_string())?;
    let local = loopback_literal(host);
    let mut addresses = (host_key, port)
        .to_socket_addrs()
        .map_err(|e| format!("the MCP host did not resolve: {e}"))?
        .map(|socket| socket.ip());
    let found = addresses
        .by_ref()
        .find(|ip| if local { ip.is_loopback() } else { !blocked_ip(*ip) && !ip.is_loopback() })
        .ok_or_else(|| "the MCP host resolves only to a blocked address".to_string())?;
    if addresses.any(|ip| ip.is_loopback() != local || (!local && blocked_ip(ip))) {
        return Err("the MCP host has a second, blocked address".into());
    }
    Ok(if found.is_ipv6() {
        format!("[{host_key}]:{port}:{found}")
    } else {
        format!("{host_key}:{port}:{found}")
    })
}

/// The registry itself. An unreadable or malformed file is an empty
/// registry: a broken state file must never stop a tag's turn.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registry {
    #[serde(default)]
    pub entries: Vec<McpEntry>,
}

impl Registry {
    /// Entries a person may see: their own and the box's own.
    pub fn list(&self, who: &str, admin: bool) -> Vec<&McpEntry> {
        self.entries
            .iter()
            .filter(|e| admin || e.owner == who || e.owner == EVERYONE)
            .collect()
    }

    /// One enabled entry by slug.
    pub fn find(&self, slug: &str) -> Option<&McpEntry> {
        self.entries.iter().find(|e| e.slug == slug && e.enabled)
    }

    /// Install or replace one entry. The caller's own entry is theirs;
    /// the box's own only an administrator's.
    pub fn install(&mut self, who: &str, admin: bool, entry: McpEntry) -> Result<McpEntry, String> {
        entry.checked()?;
        if let Some(kept) = self.entries.iter().find(|e| e.slug == entry.slug) {
            if !kept.editable_by(who, admin) {
                return Err(format!("not {who}'s MCP: {}", entry.slug));
            }
            if !admin && entry.owner != kept.owner {
                return Err("an MCP keeps its maker".into());
            }
        } else if self.entries.len() >= MAX_ENTRIES {
            return Err(format!("a box registers at most {MAX_ENTRIES} MCPs"));
        }
        let owner = if admin { entry.owner.clone() } else { who.to_string() };
        let at = self.entries.iter().position(|e| e.slug == entry.slug);
        let stored = McpEntry { owner, ..entry };
        stored.checked()?;
        match at {
            Some(index) => self.entries[index] = stored.clone(),
            None => self.entries.push(stored.clone()),
        }
        Ok(stored)
    }

    /// Remove one entry, with the same ownership rule.
    pub fn remove(&mut self, who: &str, admin: bool, slug: &str) -> Result<(), String> {
        let Some(kept) = self.entries.iter().find(|e| e.slug == slug) else {
            return Err(format!("no such MCP: {slug}"));
        };
        if !kept.editable_by(who, admin) {
            return Err(format!("not {who}'s MCP: {slug}"));
        }
        self.entries.retain(|e| e.slug != slug);
        Ok(())
    }
}

/// The registry file beside a tag file.
pub fn sibling_of(tag_file: &Path) -> PathBuf {
    tag_file
        .parent()
        .unwrap_or_else(|| Path::new("/var/lib/losos"))
        .join("mcps.json")
}

/// The file from the environment, else the appliance's default.
pub fn file() -> PathBuf {
    std::env::var_os(FILE_ENV)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_FILE))
}

/// Load from `file()`. An absent, unreadable or malformed file is empty.
pub fn load() -> Registry {
    load_from(&file())
}

/// Load from one path, keeping only entries that pass validation.
pub fn load_from(path: &Path) -> Registry {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Registry::default();
    };
    let Ok(value) = serde_json::from_str::<Value>(&raw) else {
        return Registry::default();
    };
    let list = value
        .get("entries")
        .and_then(Value::as_array)
        .or_else(|| value.as_array())
        .cloned()
        .unwrap_or_default();
    let entries = list
        .into_iter()
        .filter_map(|value| serde_json::from_value::<McpEntry>(value).ok())
        .filter(|entry| entry.checked().is_ok())
        .take(MAX_ENTRIES)
        .collect();
    Registry { entries }
}

/// Write to `file()`, atomically beside it.
pub fn save(registry: &Registry) -> Result<(), String> {
    save_to(registry, &file())
}

/// Write to one path through a temporary file and a rename.
pub fn save_to(registry: &Registry, path: &Path) -> Result<(), String> {
    for entry in &registry.entries {
        entry.checked()?;
    }
    if registry.entries.len() > MAX_ENTRIES {
        return Err(format!("a box registers at most {MAX_ENTRIES} MCPs"));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("the registry directory: {e}"))?;
    }
    let raw = serde_json::to_string(registry).map_err(|e| format!("the registry: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, raw).and_then(|()| std::fs::rename(&tmp, path))
        .map_err(|e| format!("the registry could not be written: {e}"))
}

/// Install through the persisted registry, for the store backend to call
/// once its route exists.
pub fn install(who: &str, admin: bool, entry: McpEntry) -> Result<McpEntry, String> {
    let mut registry = load();
    let stored = registry.install(who, admin, entry)?;
    save(&registry)?;
    Ok(stored)
}

/// Remove through the persisted registry.
pub fn remove(who: &str, admin: bool, slug: &str) -> Result<(), String> {
    let mut registry = load();
    registry.remove(who, admin, slug)?;
    save(&registry)
}

// ── The client ─────────────────────────────────────────────────────────────

fn rpc(id: u64, method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

/// A stdio MCP session: the child, its stdin and a reader that turns the
/// child's JSON lines into values. The reader stops at a size cap, and a
/// request waits at most [`IO_TIMEOUT_MS`].
struct StdioSession {
    child: Child,
    input: ChildStdin,
    answers: Receiver<Value>,
}

impl StdioSession {
    fn open(entry: &McpEntry) -> Result<Self, String> {
        entry.checked()?;
        let Transport::Stdio { command, args } = &entry.transport else {
            return Err("this MCP is not a local command".into());
        };
        let mut call = Command::new(command);
        call.args(args)
            // A registered entry is data, not an environment: nothing in
            // lososd's credential directory reaches a server by accident.
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = call
            .spawn()
            .map_err(|e| format!("the MCP {} did not start: {e}", entry.slug))?;
        let input = child.stdin.take().ok_or_else(|| "no MCP stdin".to_string())?;
        let stdout = child.stdout.take().ok_or_else(|| "no MCP stdout".to_string())?;
        let (send, answers) = mpsc::channel();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut seen = 0usize;
            loop {
                let mut line = Vec::new();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                if line.len() > MAX_LINE_BYTES || seen + line.len() > MAX_RESPONSE_BYTES {
                    break;
                }
                seen += line.len();
                if let Ok(value) = serde_json::from_slice::<Value>(&line) {
                    if send.send(value).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(StdioSession {
            child,
            input,
            answers,
        })
    }

    fn request(&mut self, message: &Value) -> Result<Value, String> {
        let mut line = serde_json::to_vec(message).map_err(|e| format!("the MCP call: {e}"))?;
        line.push(b'\n');
        self.input
            .write_all(&line)
            .and_then(|()| self.input.flush())
            .map_err(|e| format!("the MCP did not read the call: {e}"))?;
        let wanted = message.get("id").cloned();
        loop {
            let answer = self
                .answers
                .recv_timeout(Duration::from_millis(IO_TIMEOUT_MS))
                .map_err(|_| "the MCP did not answer".to_string())?;
            // Notifications and another request's answer are not ours.
            if answer.get("id").is_some() && answer.get("id") == wanted.as_ref() {
                return answer
                    .get("result")
                    .cloned()
                    .ok_or_else(|| {
                        answer
                            .get("error")
                            .map(|e| format!("the MCP refused the call: {e}"))
                            .unwrap_or_else(|| "the MCP answered nothing".into())
                    });
            }
        }
    }
}

impl Drop for StdioSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The JSON-RPC answer to one POST, and the session id a server handed us.
fn http_request(
    url: &str,
    message: &Value,
    session: Option<&str>,
) -> Result<(Value, Option<String>), String> {
    let pin = resolve_public(url)?;
    let headers = tempfile::NamedTempFile::new()
        .map_err(|e| format!("the MCP headers could not be kept: {e}"))?;
    let body = serde_json::to_string(message).map_err(|e| format!("the MCP call: {e}"))?;
    let mut call = Command::new("curl");
    call.arg("-fsS")
        .arg("--connect-timeout")
        .arg("5")
        .arg("--max-time")
        .arg((IO_TIMEOUT_MS / 1000).to_string())
        .arg("--max-filesize")
        .arg(MAX_RESPONSE_BYTES.to_string())
        .arg("--resolve")
        .arg(&pin)
        .arg("-D")
        .arg(headers.path())
        .arg("-X")
        .arg("POST")
        .arg("-H")
        .arg("Content-Type: application/json")
        .arg("-H")
        .arg("Accept: application/json, text/event-stream")
        .arg("-d")
        .arg(&body);
    if let Some(session) = session {
        if !session.is_empty()
            && session.len() <= 256
            && !session.chars().any(char::is_control)
        {
            call.arg("-H").arg(format!("Mcp-Session-Id: {session}"));
        }
    }
    let out = call
        .arg(url)
        .output()
        .map_err(|e| format!("the MCP did not answer: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("the MCP answered {}: {}", out.status, why.chars().take(160).collect::<String>()));
    }
    if out.stdout.len() > MAX_RESPONSE_BYTES {
        return Err("the MCP answered too much".into());
    }
    let id = message.get("id").cloned();
    let text = String::from_utf8_lossy(&out.stdout);
    let mut found = None;
    for line in text.lines() {
        let data = line
            .strip_prefix("data:")
            .or_else(|| line.strip_prefix("data: "))
            .unwrap_or(line)
            .trim();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        if let Ok(value) = serde_json::from_str::<Value>(data) {
            if value.get("id") == id.as_ref() {
                found = Some(value);
            }
        }
    }
    let value = found.ok_or_else(|| "the MCP answer had no matching call".to_string())?;
    let answer = value
        .get("result")
        .cloned()
        .ok_or_else(|| format!("the MCP refused the call: {}", value.get("error").unwrap_or(&Value::Null)))?;
    // The session id travels in the headers, never in a tool's text.
    let header_text = std::fs::read_to_string(headers.path()).unwrap_or_default();
    let session_id = header_text.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim().eq_ignore_ascii_case("mcp-session-id"))
            .then(|| value.trim().to_string())
            .filter(|v| !v.is_empty())
    });
    Ok((answer, session_id))
}

/// One JSON-RPC session, then one method. Both transports answer the
/// same shape; a failure is one call's error, not a turn's.
fn exchange(entry: &McpEntry, method: &str, params: Value) -> Result<Value, String> {
    entry.checked()?;
    let init = rpc(1, "initialize", json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {},
        "clientInfo": { "name": "losos-tag", "version": crate::version::VERSION },
    }));
    match &entry.transport {
        Transport::Stdio { .. } => {
            let mut session = StdioSession::open(entry)?;
            let _ = session.request(&init)?;
            let _ = session.request(&json!({
                "jsonrpc": "2.0", "method": "notifications/initialized"
            }));
            session.request(&rpc(2, method, params))
        }
        Transport::Http { url } => {
            let (_, session) = http_request(url, &init, None)?;
            let _ = http_request(
                url,
                &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
                session.as_deref(),
            )?;
            let (answer, _) = http_request(url, &rpc(2, method, params), session.as_deref())?;
            Ok(answer)
        }
    }
}

/// A bounded, control-free string from an untrusted server. Never HTML,
/// never passed to a shell, never more than `max` characters.
pub fn clean_string(raw: &str, max: usize) -> String {
    raw.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .take(max)
        .collect()
}

/// The tools an MCP advertises, as `{name, description, inputSchema}`.
pub fn list_tools(entry: &McpEntry) -> Result<Vec<Value>, String> {
    let answer = exchange(entry, "tools/list", json!({}))?;
    let tools = answer
        .get("tools")
        .and_then(Value::as_array)
        .ok_or_else(|| "the MCP listed no tools".to_string())?;
    Ok(tools
        .iter()
        .take(64)
        .filter_map(|tool| {
            let name = tool.get("name")?.as_str()?;
            if name.is_empty() || name.chars().count() > 128 {
                return None;
            }
            let description = tool
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("");
            let schema = tool.get("inputSchema").cloned().unwrap_or_else(|| json!({}));
            Some(json!({
                "name": clean_string(name, 128),
                "description": clean_string(description, 1_000),
                "inputSchema": if schema.is_object() { schema } else { json!({}) },
            }))
        })
        .collect())
}

/// Call one tool and return its bounded text. `isError` is an error to
/// the caller, not a result to show the model as fact.
pub fn call_tool(entry: &McpEntry, name: &str, arguments: &Value) -> Result<String, String> {
    if name.is_empty() || name.chars().count() > 128 || has_control(name) {
        return Err("no such MCP tool".into());
    }
    let args = match arguments {
        Value::Object(_) => arguments.clone(),
        Value::Null => json!({}),
        _ => return Err("the tool arguments are not an object".into()),
    };
    let answer = exchange(entry, "tools/call", json!({ "name": name, "arguments": args }))?;
    if answer.get("isError") == Some(&Value::Bool(true)) {
        return Err("the MCP tool failed".into());
    }
    let content = answer
        .get("content")
        .and_then(Value::as_array)
        .ok_or_else(|| "the MCP tool answered nothing".to_string())?;
    let mut text = String::new();
    for item in content.iter().take(16) {
        if item.get("type").and_then(Value::as_str) != Some("text") {
            continue;
        }
        if let Some(part) = item.get("text").and_then(Value::as_str) {
            text.push_str(&clean_string(part, MAX_TOOL_TEXT_CHARS));
            if text.chars().count() >= MAX_TOOL_TEXT_CHARS {
                break;
            }
        }
    }
    if text.trim().is_empty() {
        return Err("the MCP tool answered no text".into());
    }
    Ok(text)
}

/// The store backend owns its installed-records file. This adapter only
/// looks, and an absent or broken file is an empty list, not a failed
/// turn. `values` is dropped: an install's own settings may hold secrets.
pub fn store_installed() -> Value {
    let override_path = std::env::var_os("LOSOS_STORE_INSTALLED_FILE")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);
    // The store backend owns this file; either layout it writes is fine,
    // and neither existing is the normal case on a fresh box.
    let candidates = override_path.map_or_else(
        || {
            vec![
                PathBuf::from("/var/lib/losos/store/installed.json"),
                PathBuf::from("/var/lib/losos/store.json"),
            ]
        },
        |path| vec![path],
    );
    let raw = candidates
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_default();
    let value = serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({ "items": [] }));
    let list = value
        .get("items")
        .and_then(Value::as_array)
        .or_else(|| value.as_array())
        .cloned()
        .unwrap_or_default();
    let items: Vec<Value> = list
        .into_iter()
        .filter_map(|item| {
            let kind = item.get("kind")?.as_str()?;
            if kind != "service" {
                return None;
            }
            let field = |name: &str| {
                item.get(name)
                    .and_then(Value::as_str)
                    .map(|s| Value::from(clean_string(s, 255)))
                    .unwrap_or(Value::Null)
            };
            Some(json!({
                "id": field("id"), "itemId": field("itemId"), "kind": kind,
                "name": field("name"), "source": field("source"),
                "publisher": field("publisher"), "target": field("target"),
                "assistantSlug": field("assistantSlug"),
            }))
        })
        .take(128)
        .collect();
    json!({ "items": items, "total": items.len() })
}
