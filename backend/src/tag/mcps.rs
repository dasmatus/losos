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
//! are ever called, and only enabled entries whose slug an assistant names are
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

use std::net::{IpAddr, ToSocketAddrs};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub use losos_ai_core::tag::mcp::{HostName, McpEntry, McpLimit, Registry, Transport};
use losos_ai_core::tag::mcp::{Installed, McpUrl, Rpc, ToolAnswer, ToolAsk, ToolList};

mod http;
mod lines;
mod registry_file;
mod stdio;

use registry_file::RegistryFile;

/// Where the registry lives unless the environment moves it.
pub const DEFAULT_FILE: &str = "/var/lib/losos/tag/mcps.json";
/// `LOSOS_TAG_MCPS_FILE`; the sibling of `LOSOS_TAG_FILE` in production.
pub const FILE_ENV: &str = "LOSOS_TAG_MCPS_FILE";

/// The box's resolver, asked for a name's addresses.
pub struct Dns;

impl Dns {
    /// Every address of `host`.
    /// # Errors
    /// What the resolver said, when it has none.
    pub fn lookup(host: &str, port: u16) -> Result<Vec<IpAddr>, String> {
        (host, port)
            .to_socket_addrs()
            .map(|found| found.map(|socket| socket.ip()).collect())
            .map_err(|e| e.to_string())
    }
}

/// The pin for an outgoing request: `host:port:ip`, for a
/// **local/self-hosted** endpoint only. DNS is asked here again, and every
/// address must be local, so it cannot rebind between check and connect.
/// # Errors
/// The reason, when the url is not local or does not resolve.
pub fn resolve_local(url: &str) -> Result<String, String> {
    McpUrl::parse(url)?.pin(&Dns::lookup)
}

/// The file from the environment, else the appliance's default.
pub fn file() -> PathBuf {
    std::env::var_os(FILE_ENV)
        .filter(|v| !v.is_empty())
        .map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from)
}

/// Load from `file()`. An absent, unreadable or malformed file is empty.
#[must_use]
pub fn load() -> Registry {
    load_from(&file())
}

/// Load from one path, keeping only entries that are well formed.
#[must_use]
pub fn load_from(path: &Path) -> Registry {
    RegistryFile::read(path).unwrap_or_default()
}

/// Write to `file()`, atomically beside it.
pub(crate) fn save(registry: &Registry) -> Result<(), String> {
    save_to(registry, &file())
}

/// Write to one path through a temporary file and a rename.
/// # Errors
/// The reason, when the file cannot be written.
pub fn save_to(registry: &Registry, path: &Path) -> Result<(), String> {
    let raw = registry.text()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("the registry directory: {e}"))?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, raw)
        .and_then(|()| std::fs::rename(&tmp, path))
        .map_err(|e| format!("the registry could not be written: {e}"))
}

/// Install through the persisted registry, for the store backend to call
/// once its route exists.
/// # Errors
/// The reason, when the entry is refused or not the caller's.
pub fn install(who: &str, admin: bool, entry: McpEntry) -> Result<McpEntry, String> {
    let mut registry = RegistryFile::read(&file())?;
    let stored = registry.install(who, admin, entry, &Dns::lookup)?;
    save(&registry)?;
    Ok(stored)
}

/// Remove through the persisted registry.
/// # Errors
/// The reason, when the entry is missing or not the caller's.
pub fn remove(who: &str, admin: bool, slug: &str) -> Result<(), String> {
    let mut registry = RegistryFile::read(&file())?;
    registry.remove(who, admin, slug)?;
    save(&registry)
}

// ── The client ─────────────────────────────────────────────────────────────

/// One JSON-RPC session, then one method. Both transports answer the
/// same shape; a failure is one call's error, not a turn's.
fn exchange(entry: &McpEntry, method: &str, params: &Value) -> Result<Value, String> {
    entry.checked(&Dns::lookup)?;
    let init = Rpc::initialize(crate::version::VERSION);
    match entry.transport() {
        Transport::Stdio { .. } => {
            let session = stdio::StdioSession::open(entry)?;
            let _ = session.request(&init)?;
            session.notify(&Rpc::initialized())?;
            session.request(&Rpc::call(method, params))
        }
        Transport::Http { url } => {
            let server = http::HttpServer::new(url);
            let (_, session) = server.request(&init, None)?;
            let _ = server.request(&Rpc::initialized(), session.as_deref())?;
            let (answer, _) = server.request(&Rpc::call(method, params), session.as_deref())?;
            Ok(answer)
        }
    }
}

/// The tools an MCP advertises, as `{name, description, inputSchema}`.
/// # Errors
/// The reason, when the MCP cannot be reached or answers badly.
pub fn list_tools(entry: &McpEntry) -> Result<Vec<Value>, String> {
    ToolList::read(&exchange(entry, "tools/list", &json!({}))?)
}

/// Call one tool and return its bounded text. `isError` is an error to
/// the caller, not a result to show the model as fact.
/// # Errors
/// The reason, when the call fails or the tool says `isError`.
pub fn call_tool(entry: &McpEntry, name: &str, arguments: &Value) -> Result<String, String> {
    let params = ToolAsk::new(name, arguments).params()?;
    ToolAnswer::text(&exchange(entry, "tools/call", &params)?)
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
            vec![super::store_mcps::StoreDir::on_box()
                .path()
                .join("store.json")]
        },
        |path| vec![path],
    );
    let raw = candidates
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_default();
    Installed::view(&raw)
}
