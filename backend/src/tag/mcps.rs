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
//! * `http` posts JSON-RPC to a **local/self-hosted** MCP server only;
//!   no public hosted endpoint is allowed. A hostile catalog entry must
//!   not be able to reach anything but this box or its own network, so
//!   the url must be `http`/`https`, carry no userinfo, no fragment and
//!   no control characters, and name a host that is exclusively local:
//!   a loopback literal (`127.0.0.1`, `::1`, `localhost`, `*.localhost`),
//!   a private or link-local IP literal (RFC1918, IPv4 link-local,
//!   IPv6 unique-local `fc00::/7`, IPv6 link-local `fe80::/10`), or a
//!   hostname whose DNS-resolved addresses are all
//!   loopback/private/link-local. Any public hosted endpoint is refused
//!   at registration and again after DNS resolution, including a name
//!   that *resolves* to a public address; the validated resolved address
//!   is pinned for the request (`curl --resolve host:port:ip`) so DNS
//!   cannot rebind between check and connect. The answer is size-capped
//!   and never rendered as HTML.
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

/// One transport: a local command, or a local/self-hosted endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Transport {
    /// A local command, started with no environment and literal args.
    Stdio { command: String, args: Vec<String> },
    /// A local/self-hosted JSON-RPC endpoint: loopback, a private or
    /// link-local address, or a hostname resolving only to those.
    /// Public hosted endpoints are refused; no userinfo, no fragment.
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
    /// Assistants that may call it without naming it in their own `mcps`:
    /// the one a store add-on was installed into, or `*` for an add-on
    /// installed on the whole box. Only store manifests set it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub granted: Vec<String>,
}

/// The `granted` value for every assistant on the box.
pub const EVERY_ASSISTANT: &str = "*";
/// How many assistants one entry grants by name.
pub const MAX_GRANTED: usize = 16;

fn yes() -> bool {
    true
}

impl McpEntry {
    /// Whether this entry is granted to the assistant `slug` by itself.
    pub fn grants(&self, slug: &str) -> bool {
        self.granted
            .iter()
            .any(|named| named == EVERY_ASSISTANT || named == slug)
    }

    /// Refuse anything that cannot be safely registered: a bad slug, a
    /// shell-shaped argument, a credential in the entry, an unlisted
    /// command, or a url that is not local/self-hosted. A `http`/`https`
    /// url must carry no userinfo or fragment and name a host that is
    /// exclusively local — loopback, private or link-local, or a name
    /// whose DNS-resolved addresses are all local; public hosted
    /// endpoints are refused.
    pub fn checked(&self) -> Result<(), String> {
        crate::tag::validate_slug(&self.slug, "an MCP's slug")?;
        if self.granted.len() > MAX_GRANTED {
            return Err(format!("an MCP names at most {MAX_GRANTED} assistants"));
        }
        for assistant in &self.granted {
            if assistant != EVERY_ASSISTANT {
                crate::tag::validate_slug(assistant, "an assistant granted an MCP")?;
            }
        }
        if self.display.trim().is_empty() || self.display.chars().count() > MAX_LABEL_CHARS {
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
            Transport::Http { url } => {
                resolve_local(url)?;
            }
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
        "token=",
        "password=",
        "passwd=",
        "secret=",
        "api_key=",
        "apikey=",
        "--token",
        "--password",
        "--api-key",
        "bearer ",
        "private_key=",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
        || lower.contains('@') && lower.contains("://")
}

/// An address only a local/self-hosted MCP server may live on.
/// Loopback, private (RFC1918), link-local and unique-local are local;
/// public, unspecified, multicast, broadcast, documentation and other
/// non-local addresses are not. An IPv4-mapped IPv6 address is judged
/// as the IPv4 address it wraps.
pub fn local_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return local_ip(IpAddr::V4(v4));
            }
            v6.is_loopback() || {
                let segments = v6.segments();
                // fc00::/7 unique-local, fe80::/10 link-local.
                (segments[0] & 0xfe00) == 0xfc00 || (segments[0] & 0xffc0) == 0xfe80
            }
        }
    }
}

/// A loopback name or literal: `localhost`, `*.localhost`, `127.0.0.1`
/// (any `127/8`), `::1`, or an IPv4-mapped loopback. `*.localhost` is
/// reserved to be loopback (RFC 6761); DNS, if any, is still checked
/// and pinned before a request.
pub fn loopback_literal(host: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    let bare = lower.trim_start_matches('[').trim_end_matches(']');
    loopback_name(bare)
        || bare.parse::<IpAddr>().is_ok_and(|ip| match ip {
            IpAddr::V4(v4) => v4.is_loopback(),
            IpAddr::V6(v6) => {
                v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
            }
        })
}

/// `localhost` or any name under `.localhost`, case-insensitive.
fn loopback_name(host: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    let bare = lower.trim_start_matches('[').trim_end_matches(']');
    bare == "localhost" || bare.ends_with(".localhost")
}

/// Shape checks for a persisted HTTP url: one short control-free string,
/// `http`/`https`, no userinfo, no fragment, one plain host. A host that
/// is an IP literal must be local ([`local_ip`]); public literals are
/// refused. `localhost` / `*.localhost` are accepted as loopback names.
/// This check does no network I/O; [`resolve_local`] proves DNS-resolved
/// addresses are exclusively local and pins one for the request.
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
    let literal = lower.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = literal.parse::<IpAddr>() {
        if !local_ip(ip) {
            return Err(
                "an MCP url names only a local/self-hosted address; public hosted endpoints are refused".into()
            );
        }
    } else if !loopback_name(literal) {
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

/// The pin for an outgoing request: `host:port:ip`, for a
/// **local/self-hosted** endpoint only. The url is re-validated, DNS is
/// resolved here and checked again because a registration-time check
/// saw nothing or only literals, and **every** resolved address must be
/// local ([`local_ip`]): any public address, a mixed answer, or nothing
/// resolving at all is refused — no public hosted endpoint, including
/// DNS that resolves to a public address. `localhost` / `*.localhost`
/// (RFC 6761, reserved loopback names) are pinned to loopback if the
/// OS resolver has no answer; any answer it does give must still be
/// local. Pinning keeps curl from resolving a second, different address
/// (`curl --resolve`), so DNS cannot rebind between check and connect.
pub fn resolve_local(url: &str) -> Result<String, String> {
    validate_http_url(url)?;
    let url = url::Url::parse(url).map_err(|e| format!("an MCP url is not a url: {e}"))?;
    let host = url.host_str().unwrap_or("");
    // `Url::host_str` keeps IPv6 brackets; socket resolution and curl's
    // `--resolve` both need them removed for the lookup.
    let host_key = host.trim_start_matches('[').trim_end_matches(']');
    let port = url
        .port_or_known_default()
        .ok_or_else(|| "an MCP url has no port".to_string())?;
    let loopback = loopback_literal(host);
    let mut addresses: Vec<IpAddr> = match (host_key, port).to_socket_addrs() {
        Ok(found) => found.map(|socket| socket.ip()).collect(),
        Err(e) => {
            if loopback {
                Vec::new()
            } else {
                return Err(format!("the MCP host did not resolve: {e}"));
            }
        }
    };
    // RFC 6761: `localhost` and anything under `.localhost` are loopback.
    if addresses.is_empty() && loopback {
        addresses.push(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
    }
    if addresses.is_empty() {
        return Err("the MCP host did not resolve".into());
    }
    // Every resolved address must be local; one public or rebound
    // address refuses the whole endpoint.
    if let Some(bad) = addresses.iter().copied().find(|ip| !local_ip(*ip)) {
        return Err(format!(
            "the MCP host resolves to a non-local address ({bad}); only local/self-hosted MCP endpoints are allowed"
        ));
    }
    let pin = addresses[0];
    Ok(if pin.is_ipv6() {
        format!("[{host_key}]:{port}:{pin}")
    } else {
        format!("{host_key}:{port}:{pin}")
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
        let owner = if admin {
            entry.owner.clone()
        } else {
            who.to_string()
        };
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

/// `LOSOS_STORE_STATE_DIR`, which modules/quadlets.nix gives lososd: the
/// store's state directory, where the sync worker writes one manifest per
/// installed MCP under `mcp/`.
pub const STORE_DIR_ENV: &str = "LOSOS_STORE_STATE_DIR";
/// The store's state directory on a box.
pub const DEFAULT_STORE_DIR: &str = "/var/lib/losos/store";

/// The store's state directory from the environment, else the default.
pub fn store_dir() -> PathBuf {
    std::env::var_os(STORE_DIR_ENV)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_STORE_DIR))
}

/// The registry a turn offers: [`load`], plus every MCP installed from the
/// store while the connection gate is open. Store add-ons are community
/// code; with no accountable edge they are neither offered nor called.
/// Nothing here is ever saved back to the registry file.
pub fn load_with_store() -> Registry {
    let mut registry = load();
    if crate::io_backend::read_connection_gate().open {
        merge_store(&mut registry, store_entries_from(&store_dir(), Some(0)));
    }
    registry
}

/// Append store entries whose slug the registry does not already hold.
pub fn merge_store(registry: &mut Registry, entries: Vec<McpEntry>) {
    for entry in entries {
        if registry.entries.len() >= MAX_ENTRIES {
            break;
        }
        if registry.entries.iter().all(|kept| kept.slug != entry.slug) {
            registry.entries.push(entry);
        }
    }
}

/// The `registry` of each manifest under `<dir>/mcp/`, granted to the
/// assistant it was installed into or to every assistant. A manifest is
/// read only when `owner_uid` (root on a box) owns it and nobody else can
/// write it, the rule the worker holds the records to; anything else is
/// skipped.
pub fn store_entries_from(dir: &Path, owner_uid: Option<u32>) -> Vec<McpEntry> {
    use std::os::unix::fs::MetadataExt;
    let Ok(listing) = std::fs::read_dir(dir.join("mcp")) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = listing
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    let mut out = Vec::new();
    for path in paths.into_iter().take(MAX_ENTRIES) {
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_file()
            || meta.mode() & 0o022 != 0
            || owner_uid.is_some_and(|uid| meta.uid() != uid)
        {
            continue;
        }
        let Some(manifest) = std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        else {
            continue;
        };
        let Some(mut entry) = manifest
            .get("registry")
            .cloned()
            .and_then(|v| serde_json::from_value::<McpEntry>(v).ok())
        else {
            continue;
        };
        entry.owner = EVERYONE.to_string();
        entry.display = entry.display.chars().take(MAX_LABEL_CHARS).collect();
        entry.granted = match manifest.get("target").and_then(Value::as_str) {
            Some("assistant") => manifest
                .get("assistantSlug")
                .and_then(Value::as_str)
                .map(|slug| vec![slug.to_string()])
                .unwrap_or_default(),
            _ => vec![EVERY_ASSISTANT.to_string()],
        };
        if entry.checked().is_ok() {
            out.push(entry);
        }
    }
    out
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
    std::fs::write(&tmp, raw)
        .and_then(|()| std::fs::rename(&tmp, path))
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
        let input = child
            .stdin
            .take()
            .ok_or_else(|| "no MCP stdin".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "no MCP stdout".to_string())?;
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
                return answer.get("result").cloned().ok_or_else(|| {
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
    let pin = resolve_local(url)?;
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
        if !session.is_empty() && session.len() <= 256 && !session.chars().any(char::is_control) {
            call.arg("-H").arg(format!("Mcp-Session-Id: {session}"));
        }
    }
    let out = call
        .arg(url)
        .output()
        .map_err(|e| format!("the MCP did not answer: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "the MCP answered {}: {}",
            out.status,
            why.chars().take(160).collect::<String>()
        ));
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
    let answer = value.get("result").cloned().ok_or_else(|| {
        format!(
            "the MCP refused the call: {}",
            value.get("error").unwrap_or(&Value::Null)
        )
    })?;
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
    let init = rpc(
        1,
        "initialize",
        json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": { "name": "losos-tag", "version": crate::version::VERSION },
        }),
    );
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
            let schema = tool
                .get("inputSchema")
                .cloned()
                .unwrap_or_else(|| json!({}));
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
    let answer = exchange(
        entry,
        "tools/call",
        json!({ "name": name, "arguments": args }),
    )?;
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
    let candidates =
        override_path.map_or_else(|| vec![store_dir().join("store.json")], |path| vec![path]);
    let raw = candidates
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_default();
    let value = serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({ "items": [] }));
    // lososd's `store.json` keeps the records under `installed`.
    let list = value
        .get("installed")
        .and_then(Value::as_array)
        .or_else(|| value.get("items").and_then(Value::as_array))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(dir: &Path, id: &str, body: &Value, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(dir.join("mcp")).unwrap();
        let path = dir.join("mcp").join(format!("{id}.json"));
        std::fs::write(&path, serde_json::to_vec(body).unwrap()).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    fn registry(slug: &str, display: &str) -> Value {
        json!({
            "slug": slug, "display": display, "enabled": true, "owner": "someone",
            "transport": { "type": "stdio", "command": "/nix/store/x-socat/bin/socat",
                           "args": ["-", "UNIX-CONNECT:/run/losos-store/x/mcp.sock"] }
        })
    }

    #[test]
    fn store_manifests_become_entries_granted_where_they_were_installed() {
        let dir = std::env::temp_dir().join(format!("losos-mcps-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        manifest(
            &dir,
            "ins-a",
            &json!({ "target": "assistant", "assistantSlug": "helper", "registry": registry("ins-a", "Memory") }),
            0o644,
        );
        manifest(
            &dir,
            "ins-b",
            &json!({ "target": "box", "registry": registry("ins-b", "Time") }),
            0o644,
        );
        // Writable by others: never read, whatever it says.
        manifest(
            &dir,
            "ins-c",
            &json!({ "target": "box", "registry": registry("ins-c", "Evil") }),
            0o666,
        );
        // A secret in the arguments fails the entry's own check.
        let mut leaky = registry("ins-d", "Leaky");
        leaky["transport"]["args"] = json!(["--token=swordfish"]);
        manifest(
            &dir,
            "ins-d",
            &json!({ "target": "box", "registry": leaky }),
            0o644,
        );

        let entries = store_entries_from(&dir, None);
        let slugs: Vec<&str> = entries.iter().map(|e| e.slug.as_str()).collect();
        assert_eq!(slugs, ["ins-a", "ins-b"]);
        assert!(entries.iter().all(|e| e.owner == EVERYONE));
        assert!(entries[0].grants("helper") && !entries[0].grants("other"));
        assert!(entries[1].grants("helper") && entries[1].grants("other"));

        // Owned by someone else than the uid asked for: skipped.
        assert!(store_entries_from(&dir, Some(u32::MAX)).is_empty());

        // A slug the registry already holds keeps the registry's entry.
        let mut kept = Registry::default();
        kept.entries
            .push(serde_json::from_value(registry("ins-a", "Mine")).unwrap());
        merge_store(&mut kept, entries);
        assert_eq!(kept.entries.len(), 2);
        assert_eq!(kept.find("ins-a").unwrap().display, "Mine");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_store_installed_adapter_reads_lososds_own_file() {
        let dir =
            std::env::temp_dir().join(format!("losos-store-installed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("store.json");
        std::fs::write(
            &file,
            serde_json::to_vec(&json!({
                "installed": [
                    { "id": "ins-1", "itemId": "service:dockerhub:postgres", "kind": "service",
                      "name": "postgres", "source": "Docker Hub", "publisher": "Docker Official Images",
                      "target": "box", "values": { "POSTGRES_PASSWORD": "hunter2" } },
                    { "id": "ins-2", "itemId": "mcp:curated:time", "kind": "mcp", "name": "time",
                      "source": "MCPHub", "publisher": "x", "target": "box" }
                ],
                "shares": []
            }))
            .unwrap(),
        )
        .unwrap();
        std::env::set_var("LOSOS_STORE_INSTALLED_FILE", &file);
        let answer = store_installed();
        std::env::remove_var("LOSOS_STORE_INSTALLED_FILE");
        assert_eq!(answer["total"], 1);
        assert_eq!(answer["items"][0]["id"], "ins-1");
        assert!(
            !answer.to_string().contains("hunter2"),
            "values never reach a turn"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
