//! The app store: external catalogues, installs and shares.
//!
//! The admin UI's contract is `admin-ui/app/src/store/{types,api}.ts`; every
//! document here is field-for-field that contract. The module is deliberately
//! split in three:
//!
//!   * pure parsing of the upstream documents (MCPHub, the OpenChamber
//!     integration registry, Docker Hub's search API and GitHub's tree/front
//!     matter), conservative enough that a changed upstream shape costs a
//!     row rather than a panic;
//!   * a small [`Wire`] effect, implemented by `io_backend` with one bounded
//!     `curl` per call and by `fake` with canned bodies;
//!   * commands against [`crate::losos::Losos`], so every mutation runs under
//!     the daemon's state lock and lands in one aggregate file plus one file
//!     per installed item (`/var/lib/losos/store/`, under `$LOSOS_STATE_DIR`).
//!
//! Nothing here renders upstream HTML, follows a caller-supplied URL or runs
//! an upstream command. Every string is bounded, checked for control
//! characters and re-encoded before it reaches JSON, a path or a URL. The
//! only hosts this module can ask are in [`FETCH_HOSTS`], and the URL check
//! runs again in the real backend before curl is exec'd.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

use crate::losos::Losos;

// ── Wire contract ──────────────────────────────────────────────────────────

/// What kind of thing a store entry is. Mirrors the UI's `StoreKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StoreKind {
    Mcp,
    Service,
    Skill,
    Config,
}

impl StoreKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mcp => "mcp",
            Self::Service => "service",
            Self::Skill => "skill",
            Self::Config => "config",
        }
    }
}

/// One entry of a catalogue. Mirrors the UI's `StoreItem` exactly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreItem {
    pub id: String,
    pub kind: StoreKind,
    pub name: String,
    pub summary: String,
    pub source: String,
    pub publisher: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(rename = "installRef")]
    pub install_ref: String,
    #[serde(default, rename = "iconUrl", skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
}

/// Answer of `GET /api/store/{mcps,services,skills}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreList {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<StoreKind>,
    pub items: Vec<StoreItem>,
    pub total: usize,
    /// On the MCP list only: whether add-ons may be installed and run on
    /// this box now (`losos_gate`). Browsing stays open either way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<losos_gate::View>,
}

/// Where an install lands. Mirrors the UI's `StoreInstallTarget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallTarget {
    Assistant,
    Box,
}

impl InstallTarget {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Assistant => "assistant",
            Self::Box => "box",
        }
    }
}

/// A request the caller can fix by sending a different one: 400 with the
/// sentence, never a journal-only 500.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);

/// The caller is signed in but may not do this: 403.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Forbidden(pub String);

/// The connection gate is closed: an agent add-on needs a primary or
/// tertiary connection (`losos_gate`). 409 with the gate's `reason`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", .0.sentence().unwrap_or("the connection gate is closed"))]
pub struct Closed(pub losos_gate::Gate);

/// An id or token that is not on this box: 404.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Missing(pub String);

/// `POST /api/store/install`, parsed and validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRequest {
    pub item_id: String,
    pub target: InstallTarget,
    pub assistant_slug: Option<String>,
    pub values: Option<Value>,
}

impl InstallRequest {
    pub fn parse(doc: &Value) -> Result<Self, Invalid> {
        let item_id = field_id(doc, "itemId")?;
        let target = match field_str(doc, "target").as_deref() {
            Some("assistant") => InstallTarget::Assistant,
            Some("box") => InstallTarget::Box,
            _ => return Err(Invalid("target must be assistant or box".into())),
        };
        let assistant_slug = match field_str(doc, "assistantSlug") {
            Some(raw) => Some(validate_slug(&raw)?),
            None if target == InstallTarget::Assistant => {
                return Err(Invalid("an assistant install needs assistantSlug".into()))
            }
            None => None,
        };
        let values = match doc.get("values") {
            None | Some(Value::Null) => None,
            Some(v) => Some(validate_values(v)?),
        };
        Ok(Self {
            item_id,
            target,
            assistant_slug,
            values,
        })
    }
}

/// One installed entry. Mirrors the UI's `StoreInstalled`: `id` is the
/// installation's own id, never the catalog item's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreInstalled {
    pub id: String,
    #[serde(rename = "itemId")]
    pub item_id: String,
    pub kind: StoreKind,
    pub name: String,
    pub source: String,
    pub publisher: String,
    #[serde(rename = "installRef")]
    pub install_ref: String,
    pub target: InstallTarget,
    #[serde(
        default,
        rename = "assistantSlug",
        skip_serializing_if = "Option::is_none"
    )]
    pub assistant_slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Value>,
    #[serde(rename = "installedAt")]
    pub installed_at: String,
    /// How the sync worker (modules/quadlets.nix) starts it: `npm`, `pip`,
    /// `cargo`, `oci` or `dockerhub`. Absent on a skill or a config, which
    /// run nothing, and on records an older build wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<String>,
    /// The package or the fully qualified image the runtime takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// The program and its arguments, when the package's own default is not
    /// the server (a folder to serve, a database path).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
}

/// Answer of `GET /api/store/installed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreInstalledList {
    pub items: Vec<StoreInstalled>,
    pub total: usize,
}

/// Answer of a delete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreRemoval {
    pub id: String,
    pub deleted: bool,
}

/// How a config travels. Mirrors the UI's `StoreShareMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShareMode {
    #[serde(alias = "git")]
    Repos,
    Link,
}

/// `POST /api/store/share`, parsed and validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareRequest {
    pub item_id: String,
    pub mode: ShareMode,
    pub repo_url: Option<String>,
    pub expires_at: Option<String>,
}

impl ShareRequest {
    pub fn parse(doc: &Value) -> Result<Self, Invalid> {
        let item_id = field_id(doc, "itemId")?;
        let mode = match field_str(doc, "mode").as_deref() {
            Some("git") | Some("repos") => ShareMode::Repos,
            Some("link") => ShareMode::Link,
            _ => return Err(Invalid("mode must be repos or link".into())),
        };
        // A signed link carries its content in the URL: values assigned to
        // it would travel with the link, so refuse them rather than silently
        // drop them. The UI makes the same promise.
        if mode == ShareMode::Link
            && doc
                .get("values")
                .is_some_and(|v| !v.is_null() && v.as_object().is_some_and(|o| !o.is_empty()))
        {
            return Err(Invalid(
                "a signed link cannot carry values; use mode repos for private values".into(),
            ));
        }
        if let Some(v) = doc.get("values").filter(|v| !v.is_null()) {
            validate_values(v)?;
        }
        let repo_url = match field_str(doc, "repoUrl") {
            Some(raw) => Some(validate_repo_url(&raw)?),
            None => None,
        };
        if mode == ShareMode::Repos && repo_url.is_none() {
            return Err(Invalid("mode repos needs repoUrl".into()));
        }
        if mode == ShareMode::Link && repo_url.is_some() {
            return Err(Invalid("mode link takes no repoUrl".into()));
        }
        let expires_at = match doc.get("expiresAt") {
            None | Some(Value::Null) => None,
            Some(Value::String(raw)) => Some(parse_expiry(raw)?),
            Some(_) => return Err(Invalid("expiresAt must be an ISO-8601 time or null".into())),
        };
        Ok(Self {
            item_id,
            mode,
            repo_url,
            expires_at,
        })
    }
}

/// A share as the UI reads it. Mirrors the UI's `StoreShare`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreShare {
    pub token: String,
    pub mode: ShareMode,
    pub item: StoreItem,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(rename = "repoUrl", skip_serializing_if = "Option::is_none")]
    pub repo_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "expiresAt", skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

/// Answer of `GET /api/store/shares`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreShareList {
    pub shares: Vec<StoreShare>,
    pub total: usize,
}

/// What lives in `/var/lib/losos/store/store.json`. The shape is fixed: the
/// quadlet worker reads the aggregate, and one file per installed item beside
/// it, without asking lososd.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub installed: Vec<StoreInstalled>,
    #[serde(default)]
    pub shares: Vec<StoreShare>,
}

// ── Validation helpers ─────────────────────────────────────────────────────

fn field_str(doc: &Value, key: &str) -> Option<String> {
    doc.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn field_id(doc: &Value, key: &str) -> Result<String, Invalid> {
    let raw = field_str(doc, key).ok_or_else(|| Invalid(format!("{key} must be a string")))?;
    validate_id(&raw).map_err(|e| Invalid(format!("{key}: {e}")))
}

/// One bounded, printable string. Control characters are refused everywhere
/// because these values land in JSON, file names, links and the journal.
pub fn clean(raw: &str, max_chars: usize) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.chars().count() > max_chars {
        return None;
    }
    if s.chars().any(|c| c.is_control()) {
        return None;
    }
    Some(s.to_string())
}

/// Ids are safe in a file name and in one URL segment. A colon/namespace
/// prefix keeps sources apart; no `/`, `?`, `#`, whitespace or dot segments.
pub fn validate_id(raw: &str) -> Result<String, Invalid> {
    let s = clean(raw, 220).ok_or_else(|| Invalid("not a usable id".into()))?;
    if !s
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
        || s.starts_with('.')
        || s.contains("..")
    {
        return Err(Invalid("not a usable id".into()));
    }
    Ok(s)
}

fn validate_slug(raw: &str) -> Result<String, Invalid> {
    let s = clean(raw, 48).ok_or_else(|| Invalid("assistantSlug is not usable".into()))?;
    if !s
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(Invalid(
            "assistantSlug is lowercase letters, digits and dashes".into(),
        ));
    }
    Ok(s)
}

/// A caller's settings: bounded, string keys and values only, no control
/// characters and no hostile depth or fan-out. Numbers stay numbers.
pub fn validate_values(v: &Value) -> Result<Value, Invalid> {
    fn walk(v: &Value, depth: usize) -> Result<(), Invalid> {
        if depth > 6 {
            return Err(Invalid("values are nested too deeply".into()));
        }
        match v {
            Value::Object(map) => {
                if map.len() > 64 {
                    return Err(Invalid("too many settings".into()));
                }
                for (key, value) in map {
                    if key.is_empty()
                        || key.chars().count() > 64
                        || !key.chars().all(|c| {
                            c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':')
                        })
                    {
                        return Err(Invalid("a setting name is not usable".into()));
                    }
                    walk(value, depth + 1)?;
                }
            }
            Value::Array(items) => {
                if items.len() > 64 {
                    return Err(Invalid("a setting has too many entries".into()));
                }
                for item in items {
                    walk(item, depth + 1)?;
                }
            }
            Value::String(s) if s.chars().count() > 4096 || s.chars().any(char::is_control) => {
                return Err(Invalid("a setting holds a string that is too long".into()));
            }
            _ => {}
        }
        Ok(())
    }
    let bytes = serde_json::to_vec(v).map_err(|_| Invalid("values are not JSON".into()))?;
    if bytes.len() > 16 * 1024 {
        return Err(Invalid("values are larger than 16 KiB".into()));
    }
    walk(v, 0)?;
    Ok(v.clone())
}

fn validate_repo_url(raw: &str) -> Result<String, Invalid> {
    let s = clean(raw, 300).ok_or_else(|| Invalid("repoUrl is not usable".into()))?;
    let lower = s.to_ascii_lowercase();
    if !(lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("ssh://")
        || lower.starts_with("git://")
        || lower.starts_with("git@"))
    {
        return Err(Invalid(
            "repoUrl must be an https, ssh, git or git@ address".into(),
        ));
    }
    Ok(s)
}

fn parse_expiry(raw: &str) -> Result<String, Invalid> {
    let parsed = chrono::DateTime::parse_from_rfc3339(raw.trim())
        .map_err(|_| Invalid("expiresAt must be an ISO-8601 time".into()))?;
    Ok(parsed.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

fn iso_time(secs: u64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp(secs as i64, 0)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".into())
}

fn expired(when: &str, now_secs: u64) -> bool {
    chrono::DateTime::parse_from_rfc3339(when)
        .map(|d| d.timestamp() < now_secs as i64)
        .unwrap_or(false)
}

/// Only an https URL on one of these hosts may be fetched. Everything else —
/// loopback, a private address, a bare IP, a userinfo trick — fails the host
/// comparison before curl is exec'd.
pub const FETCH_HOSTS: &[&str] = &[
    "www.mcphub.ai",
    "hub.docker.com",
    "api.github.com",
    "raw.githubusercontent.com",
];

pub fn validate_fetch_url(url: &str) -> Result<(), Invalid> {
    let parsed = url::Url::parse(url).map_err(|_| Invalid("not a catalog URL".into()))?;
    if parsed.scheme() != "https"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
        || parsed.fragment().is_some()
        || !FETCH_HOSTS.contains(&parsed.host_str().unwrap_or(""))
        || url.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(Invalid("not an allowed catalog URL".into()));
    }
    Ok(())
}

/// One bounded GET. The real backend implements it with one `curl` under the
/// same discipline as the app catalogue; tests hand back recorded bodies.
pub trait Wire {
    fn get(&mut self, url: &str, max_bytes: usize, timeout_secs: u32) -> Result<String, String>;
}

pub struct LososWire<'a, L: ?Sized>(pub &'a mut L);

impl<L: Losos + ?Sized> Wire for LososWire<'_, L> {
    fn get(&mut self, url: &str, max_bytes: usize, timeout_secs: u32) -> Result<String, String> {
        self.0
            .store_fetch(url, max_bytes, timeout_secs)
            .map_err(|e| e.to_string())
    }
}

// ── Tools LosOS already implements ─────────────────────────────────────────

/// The 19 tools of `backend/src/bin/losos-mcp.rs`. An external MCP server
/// with one of these names duplicates a tool this box already has.
pub const LOSOS_MCP_TOOL_NAMES: &[&str] = &[
    "box_status",
    "me",
    "cloud_search",
    "cloud_files",
    "repos_list",
    "repos_search",
    "mail_mailboxes",
    "mail_search",
    "tag_view",
    "tag_ask",
    "statistics",
    "apps_list",
    "logs_recent",
    "problems_list",
    "tag_area",
    "tag_assistant",
    "tag_skill",
    "tag_clearance",
    "tag_stop",
];

/// The 10 companion tools of `admin-ui/tui/src/agents/mcp.rs`.
pub const COMPANION_MCP_TOOL_NAMES: &[&str] = &[
    "whoami",
    "box_status",
    "cloud_list_folder",
    "cloud_find_files",
    "cloud_search_text",
    "git_list_repositories",
    "git_search_code",
    "mail_list_folders",
    "mail_search",
    "mail_read",
];

/// Case and punctuation-insensitive, so a catalog entry called `Box Status`
/// or `git.repos` is recognised as already implemented too.
pub fn tool_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

pub fn implemented_tool_names() -> BTreeSet<String> {
    LOSOS_MCP_TOOL_NAMES
        .iter()
        .chain(COMPANION_MCP_TOOL_NAMES)
        .map(|n| tool_name(n))
        .collect()
}

fn implemented_skill_names() -> BTreeSet<String> {
    let mut names = implemented_tool_names();
    for skill in crate::tag::predefined() {
        names.insert(tool_name(&skill.slug));
    }
    names
}

fn is_excluded(name: &str, excluded: &BTreeSet<String>) -> bool {
    excluded.contains(&tool_name(name))
}

// ── General parsing helpers ────────────────────────────────────────────────

fn field<'a>(obj: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .filter_map(|k| obj.get(*k))
        .filter_map(Value::as_str)
        .map(str::trim)
        .find(|s| !s.is_empty())
}

fn https_only(raw: &str, max: usize) -> Option<String> {
    let s = clean(raw, max)?;
    let rest = s.strip_prefix("https://")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    (!authority.is_empty() && !authority.contains('@') && !s.contains(char::is_whitespace))
        .then_some(s)
}

/// An http(s) endpoint, used for MCP remotes: a self-hosted server may well
/// speak plain HTTP on loopback. Host trust is decided by `is_local_mcp`.
fn http_only(raw: &str, max: usize) -> Option<String> {
    let s = clean(raw, max)?;
    let parsed = url::Url::parse(&s).ok()?;
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || s.contains(char::is_whitespace)
    {
        return None;
    }
    Some(s)
}

fn id_for(prefix: &str, raw: &str) -> String {
    let slug: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                ':'
            }
        })
        .collect();
    let slug = slug.trim_matches(':');
    let slug = if slug.is_empty() { "unnamed" } else { slug };
    format!("{prefix}:{slug}")
}

/// A checked-in subset, used when an upstream body cannot be had or parsed.
/// The rows carry the same ids as the live sources, so an install made while
/// upstream was down keeps working from the fallback.
/// The checked-in MCP subset: shown when the catalogues do not answer, and
/// what a curated id resolves to afterwards. Every row is a package that
/// exists under that name, with the program it installs.
const CURATED_MCPS: &[(&str, &str, &str, &str, &[&str])] = &[
    (
        "filesystem",
        "Read and write files in this add-on's own folder.",
        "npm:@modelcontextprotocol/server-filesystem",
        "files",
        &["mcp-server-filesystem", "/home/mcp"],
    ),
    (
        "memory",
        "A knowledge graph the assistant keeps between sessions.",
        "npm:@modelcontextprotocol/server-memory",
        "memory",
        &["mcp-server-memory"],
    ),
    (
        "sequential-thinking",
        "Work a problem out step by step, revising earlier steps.",
        "npm:@modelcontextprotocol/server-sequential-thinking",
        "reasoning",
        &["mcp-server-sequential-thinking"],
    ),
    (
        "fetch",
        "Turn a web page into text an assistant can read.",
        "pypi:mcp-server-fetch",
        "web",
        &["mcp-server-fetch"],
    ),
    (
        "git",
        "Read, search and change Git repositories in this add-on's folder.",
        "pypi:mcp-server-git",
        "development",
        &["mcp-server-git", "--repository", "/home/mcp"],
    ),
    (
        "sqlite",
        "Query and change a SQLite database in this add-on's folder.",
        "pypi:mcp-server-sqlite",
        "data",
        &["mcp-server-sqlite", "--db-path", "/home/mcp/data.sqlite"],
    ),
    (
        "time",
        "The time now in any zone, and conversions between zones.",
        "pypi:mcp-server-time",
        "productivity",
        &["mcp-server-time"],
    ),
];

fn curated_mcps() -> Vec<StoreItem> {
    CURATED_MCPS
        .iter()
        .map(|(name, summary, install, category, _)| StoreItem {
            id: id_for("mcp:curated", name),
            kind: StoreKind::Mcp,
            name: (*name).into(),
            summary: (*summary).into(),
            source: "MCPHub".into(),
            publisher: "Model Context Protocol".into(),
            verified: Some(true),
            category: Some((*category).into()),
            install_ref: (*install).into(),
            icon_url: None,
        })
        .collect()
}

// ── How an install runs ───────────────────────────────────────────────────
//
// A catalogue's install reference is display text ("npm:@scope/pkg", "npx -y
// pkg", "postgres:latest"); the sync worker in modules/quadlets.nix takes a
// runtime and a package it checks against its own allowlists. This is the
// one translation between the two, so a record lososd writes is a record the
// worker runs.

/// What the sync worker starts for one install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    /// `npm`, `pip`, `cargo`, `oci` or `dockerhub`.
    pub runtime: &'static str,
    /// The package, or the image with its registry and tag.
    pub package: String,
    /// The program and its arguments; empty for the package's default.
    pub command: Vec<String>,
}

fn npm_package(raw: &str) -> bool {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"^(@[a-z0-9][a-z0-9._-]*/)?[a-z0-9][a-z0-9._-]*(@[A-Za-z0-9._+-]+)?$")
            .expect("npm package pattern")
    })
    .is_match(raw)
        && raw.len() <= 214
}

fn pip_package(raw: &str) -> bool {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]*(==[A-Za-z0-9._+!-]+)?$")
            .expect("pip package pattern")
    })
    .is_match(raw)
        && raw.len() <= 200
}

fn cargo_crate(raw: &str) -> bool {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"^[a-z0-9][a-z0-9_-]{0,63}(@[A-Za-z0-9._+-]+)?$")
            .expect("cargo crate pattern")
    })
    .is_match(raw)
}

/// An image reference with its registry and tag spelled out, the way
/// rootless Podman resolves it without a short-name prompt: `postgres`
/// becomes `docker.io/library/postgres:latest`. `None` for anything the
/// sync worker's reference check would refuse.
pub fn qualified_image(raw: &str) -> Option<String> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        regex::Regex::new(
            r"^[a-z0-9][a-z0-9._/-]{0,200}(:[A-Za-z0-9._-]{1,64})?(@sha256:[0-9a-f]{64})?$",
        )
        .expect("image pattern")
    });
    let raw = raw.trim();
    let first = raw.split('/').next().unwrap_or("");
    let has_registry =
        raw.contains('/') && (first.contains('.') || first.contains(':') || first == "localhost");
    let full = if has_registry {
        raw.to_string()
    } else if raw.contains('/') {
        format!("docker.io/{raw}")
    } else {
        format!("docker.io/library/{raw}")
    };
    let last = full.rsplit('/').next().unwrap_or("");
    let full = if last.contains(':') || last.contains('@') {
        full
    } else {
        format!("{full}:latest")
    };
    (re.is_match(&full) && !full.contains("//") && !full.contains("..")).then_some(full)
}

/// The package a runner command names: the first word after the runner
/// that is not a flag (`npx -y pkg` is `pkg`).
fn runner_package(rest: &str) -> Option<&str> {
    rest.split_whitespace().find(|word| !word.starts_with('-'))
}

/// How the box runs a catalogue entry, or `None` when it cannot: the rule
/// the MCP list filters by and the install records by.
pub fn launch_of(item: &StoreItem) -> Option<Launch> {
    let raw = item.install_ref.trim();
    let launch = |runtime, package: String| Launch {
        runtime,
        package,
        command: Vec::new(),
    };
    match item.kind {
        StoreKind::Service => qualified_image(raw).map(|image| launch("dockerhub", image)),
        StoreKind::Mcp => {
            // `local:` is the registry's marker for a command run on the box.
            let raw = raw.strip_prefix("local:").unwrap_or(raw).trim();
            let (scheme, rest) = raw.split_once(':').unwrap_or(("", raw));
            let mut found = match scheme.to_ascii_lowercase().as_str() {
                "npm" => npm_package(rest).then(|| launch("npm", rest.to_string())),
                "pypi" | "pip" => pip_package(rest).then(|| launch("pip", rest.to_string())),
                "cargo" => cargo_crate(rest).then(|| launch("cargo", rest.to_string())),
                "docker" | "podman" => qualified_image(rest).map(|image| launch("oci", image)),
                _ => {
                    let mut words = raw.splitn(2, char::is_whitespace);
                    let runner = words.next().unwrap_or("");
                    let rest = words.next().unwrap_or("");
                    let package = runner_package(rest);
                    match runner {
                        "npx" | "bunx" => package
                            .filter(|p| npm_package(p))
                            .map(|p| launch("npm", p.to_string())),
                        "uvx" => package
                            .filter(|p| pip_package(p))
                            .map(|p| launch("pip", p.to_string())),
                        _ => None,
                    }
                }
            }?;
            if let Some((.., command)) = CURATED_MCPS.iter().find(|(name, _, install, _, _)| {
                item.id == id_for("mcp:curated", name) || *install == raw
            }) {
                found.command = command.iter().map(|w| (*w).to_string()).collect();
            }
            Some(found)
        }
        StoreKind::Skill | StoreKind::Config => None,
    }
}

fn curated_services() -> Vec<StoreItem> {
    let rows = [
        (
            "postgres",
            "PostgreSQL, the object-relational database.",
            "postgres",
            "Docker Official Images",
            "databases",
        ),
        (
            "redis",
            "An in-memory store for caching and queues.",
            "redis",
            "Docker Official Images",
            "databases",
        ),
        (
            "nginx",
            "A web server and reverse proxy.",
            "nginx",
            "Docker Official Images",
            "web",
        ),
        (
            "mariadb",
            "The community-developed MySQL-compatible database.",
            "mariadb",
            "Docker Official Images",
            "databases",
        ),
        (
            "jellyfin/jellyfin",
            "Stream your own movies and music.",
            "jellyfin/jellyfin",
            "jellyfin",
            "media",
        ),
    ];
    rows.into_iter()
        .map(|(name, summary, image, publisher, category)| StoreItem {
            id: id_for("service:dockerhub", name),
            kind: StoreKind::Service,
            name: name.rsplit('/').next().unwrap_or(name).into(),
            summary: summary.into(),
            source: "Docker Hub".into(),
            publisher: publisher.into(),
            verified: None,
            category: Some(category.into()),
            install_ref: format!("{image}:latest"),
            icon_url: None,
        })
        .collect()
}

fn curated_skills() -> Vec<StoreItem> {
    let rows = [
        (
            "architect",
            "Sketch types, signatures and module structure before code.",
            "backnotprop/pstack",
            "skills/architect/SKILL.md",
        ),
        (
            "brainstorming",
            "Explore the design space before committing to a shape.",
            "mattpocock/skills",
            "skills/brainstorming/SKILL.md",
        ),
        (
            "algorithmic-art",
            "Create generative art with seeded randomness.",
            "anthropics/skills",
            "skills/algorithmic-art/SKILL.md",
        ),
        (
            "aspnet-core",
            "Build and review ASP.NET Core applications.",
            "openai/skills",
            "skills/.curated/aspnet-core/SKILL.md",
        ),
        (
            "brainstorming-addon",
            "Stress-test a plan before showing it.",
            "dasmatus/dots",
            "skills/brainstorming-addon/SKILL.md",
        ),
    ];
    rows.into_iter()
        .filter_map(|(name, summary, source, path)| {
            // The curated rows are checked in here; they do not bypass the
            // "already implemented" rule when the box grows that skill.
            if is_excluded(name, &implemented_skill_names()) {
                return None;
            }
            Some(StoreItem {
                id: id_for("skill:curated", name),
                kind: StoreKind::Skill,
                name: name.into(),
                summary: summary.into(),
                source: source.into(),
                publisher: source.split('/').next().unwrap_or(source).into(),
                verified: None,
                category: Some("skills".into()),
                install_ref: skill_install_ref(source, "main", path),
                icon_url: None,
            })
        })
        .collect()
}

// ── MCP catalogues ─────────────────────────────────────────────────────────

pub const MCPHUB_URL: &str = "https://www.mcphub.ai/api/servers";
pub const OPENCHAMBER_REGISTRY_URL: &str =
    "https://raw.githubusercontent.com/openchamber/openchamber/main/packages/ui/src/lib/integrations-catalog/registry.ts";
pub const OPENCHAMBER_I18N_URL: &str =
    "https://raw.githubusercontent.com/openchamber/openchamber/main/packages/ui/src/lib/i18n/messages/integrations-catalog.i18n.ts";

const MCPHUB_MAX_BYTES: usize = 2 * 1024 * 1024;
const REGISTRY_MAX_BYTES: usize = 256 * 1024;
const I18N_MAX_BYTES: usize = 2 * 1024 * 1024;
const FETCH_TIMEOUT_SECS: u32 = 10;
const MAX_MCPS: usize = 200;

// ── Local-only rule for MCP entries ────────────────────────────────────────
//
// A catalogue cannot prove that the owner of a public host controls it, so
// only loopback and private addresses count as self-hosted. Everything else
// that is not a local package/command is refused: no hosted SaaS MCP, no
// cloud-only row whose install ref is just a web address.

fn local_host(host: &str) -> bool {
    let h = host
        .trim()
        .trim_matches(['[', ']'])
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if h == "localhost"
        || h == "ip6-localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
    {
        return true;
    }
    match h.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Ok(std::net::IpAddr::V6(ip)) => {
            ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
        }
        Err(_) => false,
    }
}

/// A local wrapper such as `npx mcp-remote https://mcp.linear.app/mcp` still
/// reaches a hosted service. Refuse it just like a direct remote URL.
fn has_public_endpoint(raw: &str) -> bool {
    raw.split_whitespace().any(|token| {
        let token = token.trim_matches(|c: char| matches!(c, '"' | '\'' | '(' | ')' | ',' | ';'));
        match url::Url::parse(token) {
            Ok(u) if matches!(u.scheme(), "http" | "https") => {
                !u.host_str().is_some_and(local_host)
            }
            _ => false,
        }
    })
}

/// Bare commands upstreams put in `installCommand`, all of which run on the
/// box rather than talk to a hosted HTTP endpoint.
const LOCAL_RUNNERS: &[&str] = &[
    "npx", "npm", "pnpm", "yarn", "bunx", "bun", "pipx", "pip", "python", "python3", "uvx", "uv",
    "cargo", "docker", "podman", "node",
];

/// Whether one MCP entry is installable here. Only a package-manager ref, a
/// local command, or an http(s) endpoint on loopback/a private address passes.
pub fn is_local_mcp(item: &StoreItem) -> bool {
    let raw = item.install_ref.trim();
    if raw.is_empty() || has_public_endpoint(raw) {
        return false;
    }
    let lower = raw.to_ascii_lowercase();
    for prefix in [
        "npm:", "pypi:", "pip:", "cargo:", "docker:", "podman:", "local:",
    ] {
        if lower.starts_with(prefix) && raw.len() > prefix.len() {
            return true;
        }
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return url::Url::parse(raw)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .is_some_and(|h| local_host(&h));
    }
    let runner = raw
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    LOCAL_RUNNERS.contains(&runner.as_str())
}

/// Parse MCPHub's documented array. A row missing an id or a name is dropped;
/// a field with a shape nobody expected costs that field, not the row.
pub fn parse_mcphub(body: &str) -> Vec<StoreItem> {
    let doc: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let entries = doc
        .as_array()
        .or_else(|| doc.get("servers").and_then(Value::as_array))
        .or_else(|| doc.get("data").and_then(Value::as_array));
    let Some(entries) = entries else {
        return Vec::new();
    };
    let excluded = implemented_tool_names();
    let mut out = Vec::new();
    for entry in entries {
        if !entry.is_object() {
            continue;
        }
        let raw_id = match field(entry, &["id"]) {
            Some(v) => v,
            None => continue,
        };
        let name = match clean(field(entry, &["name"]).unwrap_or(""), 80) {
            Some(v) => v,
            None => continue,
        };
        if is_excluded(&name, &excluded) {
            continue;
        }
        let package = field(entry, &["packageName"]).unwrap_or("");
        let kind = field(entry, &["packageType"]).unwrap_or("npm");
        let install_ref = if let Some(package) = clean(package, 120) {
            let scheme = match kind.to_ascii_lowercase().as_str() {
                "python" | "pypi" => "pypi",
                "docker" => "docker",
                _ => "npm",
            };
            format!("{scheme}:{package}")
        } else {
            let repo = field(entry, &["repositoryUrl"]).unwrap_or("");
            https_only(repo, 300)
                .or_else(|| clean(field(entry, &["installCommand"]).unwrap_or(""), 200))
                .unwrap_or_else(|| format!("mcphub:{raw_id}"))
        };
        let repository = field(entry, &["repositoryUrl"]).unwrap_or("");
        let publisher = clean(field(entry, &["authorName"]).unwrap_or(""), 80)
            .or_else(|| {
                repository
                    .strip_prefix("https://github.com/")
                    .and_then(|r| r.split('/').next())
                    .map(str::to_string)
            })
            .unwrap_or_else(|| "MCPHub".into());
        let item = StoreItem {
            id: id_for("mcp:mcphub", raw_id),
            kind: StoreKind::Mcp,
            name,
            summary: clean(field(entry, &["description"]).unwrap_or(""), 600)
                .unwrap_or_else(|| "An MCP server published on MCPHub.".into()),
            source: "MCPHub".into(),
            publisher,
            verified: Some(
                entry
                    .get("verified")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            ),
            category: clean(field(entry, &["category"]).unwrap_or(""), 60),
            install_ref,
            icon_url: field(entry, &["iconUrl"]).and_then(|u| https_only(u, 500)),
        };
        // The local-only rule runs here, before dedupe and before the list is
        // served. A public repository URL or a hosted install command is not
        // an install on this box.
        if is_local_mcp(&item) {
            out.push(item);
        }
    }
    out
}

/// Read one single-quoted TypeScript literal after `needle`.
fn ts_quoted(chunk: &str, needle: &str) -> Option<String> {
    let at = chunk.find(needle)? + needle.len();
    let rest = &chunk[at..];
    let mut out = String::new();
    let mut escaped = false;
    for c in rest.chars() {
        if escaped {
            out.push(match c {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            });
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if c == '\'' {
            return clean(&out, 600);
        }
        out.push(c);
    }
    None
}

/// One single-quoted item of a TypeScript array literal, e.g. `'npx'` in
/// `command: ['npx', 'server']`. Unlike `ts_quoted` this reads the opening
/// quote itself, so the first command token is not lost.
fn ts_array_item(raw: &str) -> Option<String> {
    let s = raw.trim().strip_prefix('\'')?;
    let mut out = String::new();
    let mut escaped = false;
    for c in s.chars() {
        if escaped {
            out.push(match c {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            });
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '\'' {
            return clean(&out, 600);
        } else {
            out.push(c);
        }
    }
    None
}

/// The slice of a TypeScript array literal named by `key`.
fn ts_array<'a>(chunk: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key}: [");
    let open = chunk.find(&needle)? + needle.len() - 1;
    let bytes = chunk.as_bytes();
    let mut depth = 0usize;
    let mut quote = 0u8;
    let mut escaped = false;
    for i in open..bytes.len() {
        let b = bytes[i];
        if quote != 0 {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == quote {
                quote = 0;
            }
            continue;
        }
        match b {
            b'\'' | b'"' | b'`' => quote = b,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&chunk[open + 1..i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Descriptions of `integrationsCatalog.entry.<id>.description` from the
/// English message catalog. An unmapped key leaves the caller's fallback
/// sentence; no locale other than `en` is read.
pub fn parse_descriptions(body: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Some(start) = body.find("  en: {") else {
        return out;
    };
    let tail = &body[start..];
    let end = tail.find("\n  sk: {").unwrap_or(tail.len());
    let section = &tail[..end];
    let needle = "'integrationsCatalog.entry.";
    let mut rest = section;
    while let Some(at) = rest.find(needle) {
        rest = &rest[at + 1..];
        let Some(quote_end) = rest.find("':") else {
            break;
        };
        let key = &rest[..quote_end];
        if !key.ends_with(".description") {
            continue;
        }
        // ts_quoted expects `key: '` and returns at most 600 characters.
        if let Some(value) = ts_quoted(rest, "': '") {
            out.insert(key.to_string(), value);
        }
        rest = &rest[quote_end..];
    }
    out
}

/// Parse the OpenChamber `CATALOG_ENTRIES` TypeScript array, conservatively:
/// only entries with an `mcp` component and a readable id become rows.
pub fn parse_openchamber(body: &str, descriptions: &BTreeMap<String, String>) -> Vec<StoreItem> {
    let Some(start) = body.find("export const CATALOG_ENTRIES") else {
        return Vec::new();
    };
    let entries = &body[start..];
    let excluded = implemented_tool_names();
    let mut out = Vec::new();
    // Top-level entries are the only objects at two-space indentation.
    for chunk in entries.split("\n  {\n").skip(1) {
        let id = match ts_quoted(chunk, "    id: '") {
            Some(v) => v,
            None => continue,
        };
        let name = ts_quoted(chunk, "    name: '").unwrap_or_else(|| id.clone());
        if is_excluded(&id, &excluded) || is_excluded(&name, &excluded) {
            continue;
        }
        let Some(components) = ts_array(chunk, "    components") else {
            continue;
        };
        let mcp = components
            .split("kind: '")
            .skip(1)
            .map(|piece| piece.split('\'').next().unwrap_or(""))
            .find(|kind| *kind == "mcp");
        if mcp.is_none() {
            continue;
        }
        let component = components.split("kind: 'mcp'").nth(1).unwrap_or("");
        let remote = component
            .split("url: '")
            .nth(1)
            .and_then(|r| ts_quoted(r, ""))
            .and_then(|u| http_only(&u, 500));
        let local = ts_array(component, "command")
            .map(|a| {
                a.split(',')
                    .filter_map(ts_array_item)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|s| !s.is_empty())
            .map(|s| format!("local:{s}"));
        let homepage = ts_quoted(chunk, "    homepage: '").and_then(|u| https_only(&u, 500));
        // Prefer a local command over a remote URL: an entry that can run on
        // the box stays even if it also advertises a hosted endpoint.
        let install_ref = local
            .or(remote)
            .or(homepage)
            .unwrap_or_else(|| format!("openchamber:{id}"));
        let publisher =
            ts_quoted(chunk, "    publisher: '").unwrap_or_else(|| "OpenChamber".into());
        let summary_key = format!("integrationsCatalog.entry.{id}.description");
        let item = StoreItem {
            id: id_for("mcp:openchamber", &id),
            kind: StoreKind::Mcp,
            name,
            summary: descriptions
                .get(&summary_key)
                .cloned()
                .unwrap_or_else(|| format!("An MCP server published by {publisher}.")),
            source: "OpenChamber integrations".into(),
            publisher,
            verified: Some(chunk.contains("verified: true")),
            category: ts_array(chunk, "    categories")
                .and_then(|a| ts_quoted(a, ""))
                .or_else(|| Some("integrations".into())),
            install_ref,
            icon_url: None,
        };
        // Hosted SaaS endpoints and cloud-only rows never reach the UI.
        if is_local_mcp(&item) {
            out.push(item);
        }
    }
    out
}

fn dedupe_and_cap(items: Vec<StoreItem>, cap: usize) -> Vec<StoreItem> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for item in items {
        if item.id.is_empty() || item.name.is_empty() || item.install_ref.is_empty() {
            continue;
        }
        if !seen.insert(item.id.clone()) {
            continue;
        }
        out.push(item);
        if out.len() == cap {
            break;
        }
    }
    out.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    out
}

/// `GET /api/store/mcps`: both sources, both fallbacks, the implemented tools
/// out. A source that fails or parses to nothing contributes its curated rows.
pub fn mcps(wire: &mut dyn Wire) -> StoreList {
    let mut items = Vec::new();
    match wire.get(MCPHUB_URL, MCPHUB_MAX_BYTES, FETCH_TIMEOUT_SECS) {
        Ok(body) => {
            let rows = parse_mcphub(&body);
            if rows.is_empty() {
                items.extend(curated_mcps());
            } else {
                items.extend(rows);
            }
        }
        Err(e) => {
            tracing::info!(error = %e, "MCPHub did not answer; using the checked-in subset");
            items.extend(curated_mcps());
        }
    }
    match wire.get(
        OPENCHAMBER_REGISTRY_URL,
        REGISTRY_MAX_BYTES,
        FETCH_TIMEOUT_SECS,
    ) {
        Ok(body) => {
            let descriptions = wire
                .get(OPENCHAMBER_I18N_URL, I18N_MAX_BYTES, FETCH_TIMEOUT_SECS)
                .map(|b| parse_descriptions(&b))
                .unwrap_or_default();
            let rows = parse_openchamber(&body, &descriptions);
            if rows.is_empty() {
                items.extend(curated_mcps());
            } else {
                items.extend(rows);
            }
        }
        Err(e) => {
            tracing::info!(error = %e, "the integration registry did not answer; using the checked-in subset");
            items.extend(curated_mcps());
        }
    }
    // The local-only rule is applied to every source, including the checked-in
    // subset, before dedupe and before this list is served.
    // Only what the box can start is listed: an entry whose install
    // reference names no package a runtime here takes (a repository page,
    // a free-form command) would install a record nothing ever runs.
    let items: Vec<StoreItem> = items
        .into_iter()
        .filter(|item| is_local_mcp(item) && launch_of(item).is_some())
        .collect();
    let items = dedupe_and_cap(items, MAX_MCPS);
    StoreList {
        kind: Some(StoreKind::Mcp),
        total: items.len(),
        items,
        gate: None,
    }
}

// ── Docker Hub services ────────────────────────────────────────────────────

pub const DOCKERHUB_SEARCH_URL: &str = "https://hub.docker.com/v2/search/repositories/";
const DOCKER_MAX_BYTES: usize = 512 * 1024;
const MAX_SERVICES: usize = 80;

const SERVICE_QUERIES: &[&str] = &[
    "postgres",
    "redis",
    "nginx",
    "mariadb",
    "jellyfin",
    "minio",
    "grafana",
    "prometheus",
    "home assistant",
];

fn docker_search_url(query: &str) -> String {
    format!(
        "{DOCKERHUB_SEARCH_URL}?query={}&page_size=5",
        crate::catalogue::percent_encode(query)
    )
}

/// Parse one Docker Hub search page. A repository with no `repo_name` is
/// dropped; names are re-checked before they reach an id or an image ref.
pub fn parse_docker_results(body: &str) -> Vec<StoreItem> {
    let doc: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let Some(results) = doc.get("results").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in results {
        let name = match field(entry, &["repo_name"]).and_then(|n| clean(n, 140)) {
            Some(v)
                if v.chars().all(|c| {
                    c.is_ascii_lowercase()
                        || c.is_ascii_digit()
                        || matches!(c, '/' | '-' | '_' | '.')
                }) && !v.starts_with('/')
                    && !v.ends_with('/') =>
            {
                v
            }
            _ => continue,
        };
        let owner = name.split('/').next().unwrap_or("");
        let official = entry
            .get("is_official")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        out.push(StoreItem {
            id: id_for("service:dockerhub", &name),
            kind: StoreKind::Service,
            name: name.rsplit('/').next().unwrap_or(&name).into(),
            summary: clean(field(entry, &["short_description"]).unwrap_or(""), 600)
                .unwrap_or_else(|| format!("A service published as {name} on Docker Hub.")),
            source: "Docker Hub".into(),
            publisher: if official {
                "Docker Official Images".into()
            } else {
                owner.into()
            },
            verified: official.then_some(true),
            category: None,
            install_ref: format!("{name}:latest"),
            icon_url: None,
        });
    }
    out
}

/// `GET /api/store/services`: Docker Hub's documented search API, one bounded
/// request per curated query. The whole catalogue falls back if nothing comes
/// back, so the Services pane always has rows to show.
pub fn services(wire: &mut dyn Wire) -> StoreList {
    let mut items = Vec::new();
    let mut answered = false;
    for query in SERVICE_QUERIES {
        match wire.get(
            &docker_search_url(query),
            DOCKER_MAX_BYTES,
            FETCH_TIMEOUT_SECS,
        ) {
            Ok(body) => {
                let rows = parse_docker_results(&body);
                if !rows.is_empty() {
                    answered = true;
                    items.extend(rows);
                }
            }
            Err(e) => tracing::info!(error = %e, query, "Docker Hub did not answer"),
        }
    }
    if !answered {
        items.extend(curated_services());
    }
    let items = dedupe_and_cap(items, MAX_SERVICES);
    StoreList {
        kind: Some(StoreKind::Service),
        total: items.len(),
        items,
        gate: None,
    }
}

// ── Skills ─────────────────────────────────────────────────────────────────

/// Default sources, in `owner/repo[subpath][#ref]` form. The sixth is the
/// curated part of openai/skills, as opposed to the plugins in openai/plugins.
pub const DEFAULT_SKILL_SOURCES: &[&str] = &[
    "backnotprop/pstack",
    "mattpocock/skills",
    "anthropics/skills",
    "openai/plugins",
    "openai/skills/skills/.curated",
    "dasmatus/dots",
];

/// A custom source is only ever `owner/repo[subpath][#ref]`: no scheme, no
/// host, no query, no traversal, no wildcard. It is turned into GitHub's API
/// and raw URLs here, never fetched as given.
pub fn parse_source_spec(raw: &str) -> Result<(String, String, String, String), Invalid> {
    let s = clean(raw, 300).ok_or_else(|| Invalid("not a skill source".into()))?;
    let (path, reference) = match s.split_once('#') {
        Some((p, r)) => (p, r),
        None => (s.as_str(), "main"),
    };
    if !reference
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/'))
        || reference.starts_with('.')
        || reference.contains("..")
    {
        return Err(Invalid("a skill source ref is not usable".into()));
    }
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() < 2 || parts.len() > 10 {
        return Err(Invalid("a skill source is owner/repo[subpath]".into()));
    }
    let segment_ok = |part: &str| {
        !part.is_empty()
            && part.len() <= 100
            && !part.starts_with('.')
            && part != ".."
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if !parts.iter().all(|p| segment_ok(p)) {
        return Err(Invalid(
            "a skill source has a part that is not usable".into(),
        ));
    }
    Ok((
        parts[0].to_string(),
        parts[1].to_string(),
        parts[2..].join("/"),
        reference.to_string(),
    ))
}

fn skill_install_ref(source: &str, reference: &str, path: &str) -> String {
    let dir = path.rsplit_once('/').map(|(d, _)| d).unwrap_or(path);
    let fragment = if reference == "main" {
        dir.to_string()
    } else {
        format!("{reference}:{dir}")
    };
    format!("git+https://github.com/{source}.git#{fragment}")
}

fn tree_url(owner: &str, repo: &str, reference: &str) -> String {
    format!(
        "https://api.github.com/repos/{owner}/{repo}/git/trees/{}?recursive=1",
        crate::catalogue::percent_encode(reference)
    )
}

fn raw_skill_url(owner: &str, repo: &str, reference: &str, path: &str) -> String {
    let encoded: String = path
        .split('/')
        .map(crate::catalogue::percent_encode)
        .collect::<Vec<_>>()
        .join("/");
    format!("https://raw.githubusercontent.com/{owner}/{repo}/{reference}/{encoded}")
}

#[derive(Debug, Deserialize)]
struct GitHubTree {
    tree: Vec<GitHubTreeEntry>,
}

#[derive(Debug, Deserialize)]
struct GitHubTreeEntry {
    path: String,
    #[serde(rename = "type")]
    kind: String,
}

/// YAML frontmatter, one line per key, quoted or bare. A fold marker (`>-`)
/// is left to the fallback sentence rather than guessed at.
pub fn parse_frontmatter(body: &str) -> Option<(String, String)> {
    let text = body.trim_start_matches('\u{feff}');
    let rest = text.strip_prefix("---\n")?;
    let (front, _) = rest.split_once("\n---")?;
    let mut name = None;
    let mut description = None;
    for line in front.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        let unquoted = if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            &value[1..value.len() - 1]
        } else {
            value
        };
        match key.trim() {
            "name" => name = clean(unquoted, 80),
            "description" => description = clean(unquoted, 600),
            _ => {}
        }
    }
    name.zip(description)
}

/// Which skill directories a source contributes. The path must be a
/// `SKILL.md` under a named directory, inside the requested subpath when the
/// source names one.
fn skill_paths(spec: &(String, String, String, String), body: &str) -> Vec<String> {
    let (_, _, subpath, _) = spec;
    let tree: GitHubTree = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let mut paths = Vec::new();
    for entry in tree.tree {
        if entry.kind != "blob" || !entry.path.ends_with("/SKILL.md") {
            continue;
        }
        let Some((dir, _)) = entry.path.rsplit_once('/') else {
            continue;
        };
        if !subpath.is_empty() && !dir.starts_with(&format!("{subpath}/")) {
            continue;
        }
        let name = dir.rsplit('/').next().unwrap_or("");
        if name.eq_ignore_ascii_case("docx")
            || name.eq_ignore_ascii_case("pdf")
            || name.eq_ignore_ascii_case("pptx")
            || name.eq_ignore_ascii_case("xlsx")
        {
            continue;
        }
        if is_excluded(name, &implemented_skill_names()) {
            continue;
        }
        if clean(&entry.path, 300).is_none() {
            continue;
        }
        paths.push(entry.path);
    }
    paths.sort();
    paths.truncate(6);
    paths
}

const SKILLS_MAX: usize = 96;
const SKILL_TREE_MAX_BYTES: usize = 2 * 1024 * 1024;
const SKILL_FILE_MAX_BYTES: usize = 64 * 1024;

fn custom_sources(raw: &str) -> Vec<String> {
    raw.split([',', ' ', '\n'])
        .filter_map(|s| parse_source_spec(s).ok().map(|_| s.to_string()))
        .take(8)
        .collect()
}

/// `GET /api/store/skills`: one tree request per source and a bounded number
/// of frontmatter reads. `custom_sources` is a comma/space separated list of
/// `owner/repo[subpath][#ref]`; invalid entries are ignored, never fetched.
pub fn skills(wire: &mut dyn Wire, custom_sources_raw: &str) -> StoreList {
    let mut specs = Vec::new();
    for raw in DEFAULT_SKILL_SOURCES {
        if let Ok(spec) = parse_source_spec(raw) {
            specs.push(spec);
        }
    }
    for raw in custom_sources(custom_sources_raw) {
        if let Ok(spec) = parse_source_spec(&raw) {
            specs.push(spec);
        }
    }
    let excluded = implemented_skill_names();
    let mut items = Vec::new();
    for spec in &specs {
        let (owner, repo, subpath, reference) = spec;
        let body = match wire.get(
            &tree_url(owner, repo, reference),
            SKILL_TREE_MAX_BYTES,
            FETCH_TIMEOUT_SECS,
        ) {
            Ok(v) => v,
            Err(e) => {
                tracing::info!(error = %e, source = %format!("{owner}/{repo}"), "no skill tree");
                continue;
            }
        };
        let paths = skill_paths(spec, &body);
        for path in paths {
            let front = match wire.get(
                &raw_skill_url(owner, repo, reference, &path),
                SKILL_FILE_MAX_BYTES,
                5,
            ) {
                Ok(body) => parse_frontmatter(&body),
                Err(_) => None,
            };
            let (front_name, description) = match front {
                Some(v) => v,
                None => continue,
            };
            if is_excluded(&front_name, &excluded) {
                continue;
            }
            let source = if subpath.is_empty() {
                format!("{owner}/{repo}")
            } else {
                format!("{owner}/{repo}/{subpath}")
            };
            items.push(StoreItem {
                id: id_for("skill", &format!("{owner}/{repo}:{path}")),
                kind: StoreKind::Skill,
                name: front_name,
                summary: description,
                source,
                publisher: owner.clone(),
                verified: None,
                category: path.split('/').next().map(str::to_string),
                install_ref: skill_install_ref(&format!("{owner}/{repo}"), reference, &path),
                icon_url: None,
            });
        }
    }
    if items.is_empty() {
        items.extend(curated_skills());
    }
    let items = dedupe_and_cap(items, SKILLS_MAX);
    StoreList {
        kind: Some(StoreKind::Skill),
        total: items.len(),
        items,
        gate: None,
    }
}

// ── Commands ───────────────────────────────────────────────────────────────

fn config_item(id: &str) -> StoreItem {
    let name = id.rsplit(':').next().unwrap_or(id);
    StoreItem {
        id: id.to_string(),
        kind: StoreKind::Config,
        name: name.into(),
        summary: "A configuration from this box, shared with an assistant or a signed link.".into(),
        source: "This box".into(),
        publisher: "LosOS".into(),
        verified: None,
        category: Some("config".into()),
        install_ref: id.into(),
        icon_url: None,
    }
}

fn find_item<L: Losos + ?Sized>(l: &mut L, id: &str) -> Result<StoreItem, Invalid> {
    let list = if id.starts_with("mcp:") {
        mcps(&mut LososWire(l))
    } else if id.starts_with("service:") {
        services(&mut LososWire(l))
    } else if id.starts_with("skill:") {
        skills(&mut LososWire(l), "")
    } else if id.starts_with("config:") || id.starts_with("tag-") || id.contains(":") {
        return Ok(config_item(id));
    } else {
        return Err(Invalid("unknown catalog item".into()));
    };
    if let Some(item) = list.items.into_iter().find(|item| item.id == id) {
        return Ok(item);
    }
    // A curated id stays installable after the live catalogue answers again:
    // it is what a box installed while upstream was down recorded.
    let fallback = if id.starts_with("mcp:curated:") {
        curated_mcps()
    } else if id.starts_with("skill:curated:") {
        curated_skills()
    } else {
        Vec::new()
    };
    fallback
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| Invalid("the catalog no longer offers that item".into()))
}

/// `POST /api/store/install`. One call is one record: every accepted call
/// appends its own id, and the per-item file is written beside the aggregate.
/// `admin` is checked here for Docker services, whose install is a whole-box
/// change: a signed-in person who is not an administrator is refused.
pub fn cmd_install<L: Losos + ?Sized>(
    l: &mut L,
    request: &InstallRequest,
    admin: bool,
) -> anyhow::Result<StoreInstalled> {
    if request.item_id.starts_with("service:") && !admin {
        return Err(
            Forbidden("only an administrator can install a service on this box".into()).into(),
        );
    }
    let item = find_item(l, &request.item_id).map_err(anyhow::Error::new)?;
    if request.target == InstallTarget::Assistant && item.kind == StoreKind::Service {
        return Err(
            Invalid("a service is installed on the box, not in one assistant".into()).into(),
        );
    }
    // An MCP is an agent add-on: community code, run only while the box
    // reaches an accountable edge. Services and skills stay open.
    if item.kind == StoreKind::Mcp {
        let gate = l.connection_gate();
        if !gate.open {
            return Err(Closed(gate).into());
        }
    }
    let launch = match item.kind {
        StoreKind::Mcp | StoreKind::Service => Some(launch_of(&item).ok_or_else(|| {
            Invalid("this box cannot run that entry: it names no package or image".into())
        })?),
        StoreKind::Skill | StoreKind::Config => None,
    };
    let mut state = l.load_store()?;
    let id = loop {
        let candidate = format!("ins-{}", &l.store_token()?[..16]);
        if !state.installed.iter().any(|r| r.id == candidate) {
            break candidate;
        }
    };
    let record = StoreInstalled {
        id,
        item_id: item.id.clone(),
        kind: item.kind,
        name: item.name,
        source: item.source,
        publisher: item.publisher,
        install_ref: item.install_ref,
        target: request.target,
        assistant_slug: request.assistant_slug.clone(),
        values: request.values.clone(),
        installed_at: iso_time(l.now()),
        runtime: launch.as_ref().map(|l| l.runtime.to_string()),
        package: launch.as_ref().map(|l| l.package.clone()),
        command: launch.map(|l| l.command).unwrap_or_default(),
    };
    state.installed.push(record.clone());
    l.save_store(&state)?;
    l.save_installed(&record)?;
    Ok(record)
}

/// `DELETE /api/store/installed/{id}`. Removing a service is the same
/// whole-box change as installing one, so it needs an administrator.
pub fn cmd_remove<L: Losos + ?Sized>(
    l: &mut L,
    id: &str,
    admin: bool,
) -> anyhow::Result<StoreRemoval> {
    let id = validate_id(id).map_err(anyhow::Error::new)?;
    let mut state = l.load_store()?;
    let Some(at) = state.installed.iter().position(|r| r.id == id) else {
        return Err(Missing("no installed item has that id".into()).into());
    };
    if state.installed[at].kind == StoreKind::Service && !admin {
        return Err(
            Forbidden("only an administrator can remove a service from this box".into()).into(),
        );
    }
    state.installed.remove(at);
    l.save_store(&state)?;
    l.remove_installed(&id)?;
    Ok(StoreRemoval { id, deleted: true })
}

/// `GET /api/store/installed`.
pub fn installed<L: Losos + ?Sized>(l: &mut L) -> anyhow::Result<StoreInstalledList> {
    let items = l.load_store()?.installed;
    Ok(StoreInstalledList {
        total: items.len(),
        items,
    })
}

fn signature(token: &str, item: &StoreItem, expires_at: &str) -> String {
    let material = serde_json::json!({
        "token": token,
        "item": {
            "id": item.id,
            "kind": item.kind.as_str(),
            "name": item.name,
            "installRef": item.install_ref,
        },
        "expiresAt": expires_at,
    });
    let canonical = serde_json::to_vec(&material).unwrap_or_default();
    let digest = ring::digest::digest(&ring::digest::SHA256, &canonical);
    format!(
        "sha256:{}",
        digest
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    )
}

/// `POST /api/store/share`. A share is recorded on the box, so it needs
/// an administrator, matching a service install.
pub fn cmd_share<L: Losos + ?Sized>(
    l: &mut L,
    request: &ShareRequest,
    admin: bool,
) -> anyhow::Result<StoreShare> {
    if !admin {
        return Err(
            Forbidden("only an administrator can share a store item from this box".into()).into(),
        );
    }
    let item = find_item(l, &request.item_id).map_err(anyhow::Error::new)?;
    let token = l.store_token()?;
    let signature = match request.mode {
        ShareMode::Link => Some(signature(
            &token,
            &item,
            request.expires_at.as_deref().unwrap_or(""),
        )),
        ShareMode::Repos => None,
    };
    let share = StoreShare {
        mode: request.mode,
        item,
        url: match request.mode {
            ShareMode::Link => Some(format!(
                "/api/store/share/{token}#{}",
                signature.as_deref().unwrap_or("")
            )),
            ShareMode::Repos => None,
        },
        repo_url: request.repo_url.clone(),
        signature,
        token,
        created_at: iso_time(l.now()),
        expires_at: request.expires_at.clone(),
    };
    let mut state = l.load_store()?;
    state.shares.retain(|s| s.token != share.token);
    state.shares.push(share.clone());
    l.save_store(&state)?;
    Ok(share)
}

/// `GET /api/store/shares`.
pub fn shares<L: Losos + ?Sized>(l: &mut L) -> anyhow::Result<StoreShareList> {
    let shares = l.load_store()?.shares;
    Ok(StoreShareList {
        total: shares.len(),
        shares,
    })
}

/// `GET /api/store/share/{token}`. The token is the whole check; it is 192
/// bits from the system random source and never a name someone can guess.
pub fn get_share<L: Losos + ?Sized>(l: &mut L, token: &str) -> anyhow::Result<StoreShare> {
    let token = validate_id(token).map_err(anyhow::Error::new)?;
    let now = l.now();
    l.load_store()?
        .shares
        .into_iter()
        .find(|s| s.token == token)
        .ok_or_else(|| anyhow::Error::new(Missing("no share has that token".into())))
        .and_then(|share| {
            if share
                .expires_at
                .as_deref()
                .is_some_and(|when| expired(when, now))
            {
                Err(anyhow::Error::new(Invalid("this share has expired".into())))
            } else {
                Ok(share)
            }
        })
}

/// `DELETE /api/store/share/{token}`. Revoking a share is the same
/// box-wide change as making one.
pub fn remove_share<L: Losos + ?Sized>(
    l: &mut L,
    token: &str,
    admin: bool,
) -> anyhow::Result<StoreRemoval> {
    if !admin {
        return Err(
            Forbidden("only an administrator can revoke a store share on this box".into()).into(),
        );
    }
    let token = validate_id(token).map_err(anyhow::Error::new)?;
    let mut state = l.load_store()?;
    let Some(at) = state.shares.iter().position(|s| s.token == token) else {
        return Err(Missing("no share has that token".into()).into());
    };
    state.shares.remove(at);
    l.save_store(&state)?;
    Ok(StoreRemoval {
        id: token,
        deleted: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mcphub_row_maps_onto_the_ui_item_and_a_bad_row_is_dropped() {
        let body = r#"[{
          "id":"abc-123","name":"Playwright","description":"Browser automation",
          "iconUrl":null,"authorName":"Automata Labs","repositoryUrl":"https://github.com/Automata-Labs-team/MCP-Server-Playwright",
          "packageName":"mcp-server-playwright","packageType":"npm","verified":true,
          "category":"browser-automation","installCommand":""
        },{"name":"No id","description":"x"}]"#;
        let items = parse_mcphub(body);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "mcp:mcphub:abc-123");
        assert_eq!(items[0].install_ref, "npm:mcp-server-playwright");
        assert_eq!(items[0].publisher, "Automata Labs");
        assert_eq!(items[0].verified, Some(true));
        assert_eq!(items[0].category.as_deref(), Some("browser-automation"));
    }

    #[test]
    fn the_implemented_tools_are_excluded_from_mcphub() {
        let body = r#"[
          {"id":"1","name":"Tag Skill","packageName":"tag-skill"},
          {"id":"2","name":"mail_search","packageName":"mail-search"},
          {"id":"3","name":"filesystem","packageName":"@modelcontextprotocol/server-filesystem","packageType":"npm"}
        ]"#;
        let items = parse_mcphub(body);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "filesystem");
    }

    #[test]
    fn the_integration_registry_keeps_local_and_self_hosted_mcps_only() {
        let body = r#"export const CATALOG_ENTRIES: readonly CatalogEntry[] = [
  {
    id: 'linear',
    name: 'Linear',
    publisher: 'Linear',
    verified: true,
    descriptionKey: 'integrationsCatalog.entry.linear.description',
    categories: ['product'],
    homepage: 'https://linear.app',
    components: [
      { kind: 'mcp', auth: 'oauth', remote: { url: 'https://mcp.linear.app/mcp' } },
      { kind: 'skill', source: 'openai/skills', subpath: 'skills/.curated/linear' },
    ],
  },
  {
    id: 'own-notes',
    name: 'Own Notes',
    publisher: 'Local',
    components: [{ kind: 'mcp', auth: 'none', local: { command: ['npx', 'own-notes'] } }],
  },
  {
    id: 'own-service',
    name: 'Own Service',
    publisher: 'Local',
    components: [{ kind: 'mcp', remote: { url: 'http://127.0.0.1:8787/mcp' } }],
  },
  {
    id: 'me',
    name: 'Me',
    publisher: 'X',
    components: [{ kind: 'mcp', auth: 'none', local: { command: ['npx', 'me'] } }],
  },
];"#;
        let mut descriptions = BTreeMap::new();
        descriptions.insert(
            "integrationsCatalog.entry.linear.description".into(),
            "Track issues and projects.".into(),
        );
        let items = parse_openchamber(body, &descriptions);
        let ids: Vec<_> = items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(
            ids,
            ["mcp:openchamber:own-notes", "mcp:openchamber:own-service"]
        );
        assert_eq!(items[0].install_ref, "local:npx own-notes");
        assert_eq!(items[1].install_ref, "http://127.0.0.1:8787/mcp");
    }

    #[test]
    fn the_english_messages_give_a_real_description() {
        let body = "  en: {\n    'integrationsCatalog.entry.linear.description': 'Track issues.',\n  },\n  sk: {\n    'integrationsCatalog.entry.linear.description': 'Nezavisle.',\n  },";
        let got = parse_descriptions(body);
        assert_eq!(got.len(), 1);
        assert_eq!(
            got["integrationsCatalog.entry.linear.description"],
            "Track issues."
        );
    }

    #[test]
    fn docker_results_become_one_record_per_image() {
        let body = r#"{"count":2,"results":[
          {"repo_name":"postgres","short_description":"The database","is_official":true},
          {"repo_name":"jellyfin/jellyfin","short_description":"Media","is_official":false}
        ]}"#;
        let items = parse_docker_results(body);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].install_ref, "postgres:latest");
        assert_eq!(items[0].verified, Some(true));
        assert_eq!(items[1].id, "service:dockerhub:jellyfin:jellyfin");
    }

    #[test]
    fn frontmatter_names_a_skill_and_a_changed_upstream_costs_no_panic() {
        let good =
            "---\nname: architect\ndescription: \"Sketch the shape first.\"\n---\n\n# Architect\n";
        assert_eq!(
            parse_frontmatter(good),
            Some(("architect".into(), "Sketch the shape first.".into()))
        );
        assert!(parse_frontmatter("# no frontmatter").is_none());
        let tree = r#"{"tree":[{"path":"skills/architect/SKILL.md","type":"blob"},{"path":"skills/docx/SKILL.md","type":"blob"}]}"#;
        let spec = parse_source_spec("backnotprop/pstack").unwrap();
        assert_eq!(skill_paths(&spec, tree), vec!["skills/architect/SKILL.md"]);
    }

    #[test]
    fn a_custom_source_is_only_owner_repo_subpath_and_ref() {
        assert_eq!(
            parse_source_spec("owner/repo/skills/nested#v1.2").unwrap(),
            (
                "owner".into(),
                "repo".into(),
                "skills/nested".into(),
                "v1.2".into()
            )
        );
        for bad in [
            "https://evil.example/repo",
            "owner/repo/../../etc",
            "owner/repo?x=1",
            "owner",
            "owner/repo#http://evil",
            "../repo",
        ] {
            assert!(parse_source_spec(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_allowlisted_https_hosts_may_be_fetched() {
        for good in [MCPHUB_URL, OPENCHAMBER_REGISTRY_URL, DOCKERHUB_SEARCH_URL] {
            assert!(validate_fetch_url(good).is_ok(), "{good}");
        }
        for bad in [
            "http://www.mcphub.ai/api/servers",
            "https://127.0.0.1/api",
            "https://localhost/api",
            "https://192.168.1.1/api",
            "https://www.mcphub.ai@evil.example/x",
            "https://evil.example/x",
            "file:///etc/passwd",
        ] {
            assert!(validate_fetch_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn requests_validate_their_shapes_before_anything_is_written() {
        let good = serde_json::json!({
            "itemId": "mcp:curated:filesystem", "target": "assistant",
            "assistantSlug": "main-bot", "values": {"path": "/srv"}
        });
        assert!(InstallRequest::parse(&good).is_ok());
        for bad in [
            serde_json::json!({"itemId":"x","target":"assistant"}),
            serde_json::json!({"itemId":"../x","target":"box"}),
            serde_json::json!({"itemId":"x","target":"cloud"}),
        ] {
            assert!(InstallRequest::parse(&bad).is_err(), "{bad}");
        }
        assert!(InstallRequest::parse(&serde_json::json!({
            "itemId": "x", "target": "box", "values": {}
        }))
        .is_ok());
        let link =
            serde_json::json!({"itemId":"tag-skill:find","mode":"link","values":{"secret":"x"}});
        assert!(ShareRequest::parse(&link).is_err());
        let git = serde_json::json!({"itemId":"tag-skill:find","mode":"git","repoUrl":"git@github.com:me/private.git"});
        assert!(ShareRequest::parse(&git).is_ok());
    }

    #[test]
    fn a_state_document_has_exactly_the_aggregate_shape() {
        let state = State::default();
        let doc = serde_json::to_value(&state).unwrap();
        assert_eq!(doc, serde_json::json!({"installed": [], "shares": []}));
    }
}
