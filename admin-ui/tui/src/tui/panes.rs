//! The box's panes: the web UI's home screen and its settings panes, as
//! models (`model.rs`). Same panes, same order, same words: every title,
//! detail and caption below is a key of the web UI's own catalogue, apart
//! from the few `tui.*` strings this client adds.
//!
//! Left out on purpose: Access tokens (a token cannot manage tokens), the
//! Market and Machines (trading), the Lab, Look and Hardware (pictures and a
//! GPU switch nobody sets from a terminal), and the destructive two,
//! factory reset and erase, which stay in the web UI. About says so.
//!
//! The answers are read field by field out of their JSON, the way the web
//! UI's types describe them (admin-ui/app/src/lib/api.ts); a field that is
//! missing reads as absent rather than failing the pane.

use num_traits::ToPrimitive;
use serde_json::Value;

use super::form::{Form, SettingKey};
use super::model::{
    pad, Confirm, ConfirmSpec, Control, EditTarget, Job, PaneModel, Row, Section, Span, Tone,
};
use super::resources::{Read, Resource, Resources};
use crate::graph::Ask;
use crate::i18n::{self, format_bytes, format_unix, t, Locale};
use crate::num::{Float, Whole};
use crate::theme::C;
use crate::tr;
use crate::vault::{host_name, HostRecord};

mod about;
mod advanced;
mod backup;
mod history;
mod mesh;
mod overview;
pub use advanced::OptionText;

/// Whether `LosOS` Login is holding this person to their own account.
pub fn account_held(me: &serde_json::Value) -> bool {
    me.get("locked")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|reasons| !reasons.is_empty())
}

/// The panes this person may open, in the sidebar's order. An answer that
/// does not say who they are leaves every pane, so an older box still opens.
pub fn visible_panes(me: &serde_json::Value) -> Vec<PaneId> {
    let Some(admin) = me.get("admin").and_then(serde_json::Value::as_bool) else {
        return PaneId::BOX.to_vec();
    };
    let Some(sections) = me.get("sections").and_then(serde_json::Value::as_array) else {
        return PaneId::BOX.to_vec();
    };
    if account_held(me) {
        return Vec::new();
    }
    let has = |name: &str| {
        sections
            .iter()
            .any(|section| section.as_str() == Some(name))
    };
    PaneId::BOX
        .into_iter()
        .filter(|pane| match pane.gate() {
            "signed-in" => true,
            "admin" => admin,
            other => admin || has(other),
        })
        .collect()
}

/// The crate's version, or what the build names it (`LOSOS_VERSION`).
pub const VERSION: &str = match option_env!("LOSOS_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

mod keywords {
    include!(concat!(env!("OUT_DIR"), "/pane_keywords.rs"));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaneId {
    Overview,
    Storage,
    Mesh,
    Apps,
    Network,
    Security,
    Ai,
    Advanced,
    History,
    Backup,
    About,
    Computer,
    EdgeOverview,
    EdgeSecrets,
}

impl PaneId {
    pub const BOX: [PaneId; 12] = [
        PaneId::Overview,
        PaneId::Storage,
        PaneId::Mesh,
        PaneId::Apps,
        PaneId::Network,
        PaneId::Security,
        PaneId::Ai,
        PaneId::Advanced,
        PaneId::History,
        PaneId::Backup,
        PaneId::About,
        PaneId::Computer,
    ];
    pub const EDGE: [PaneId; 2] = [PaneId::EdgeOverview, PaneId::EdgeSecrets];

    /// The web UI's id of a settings pane.
    #[must_use]
    pub fn settings_id(self) -> Option<&'static str> {
        Some(match self {
            PaneId::Storage => "storage",
            PaneId::Mesh => "mesh",
            PaneId::Apps => "apps",
            PaneId::Network => "network",
            PaneId::Security => "security",
            PaneId::Ai => "ai",
            PaneId::Advanced => "advanced",
            PaneId::History => "history",
            PaneId::Backup => "backup",
            PaneId::About => "about",
            _ => return None,
        })
    }

    /// The section of backend/sections.json this pane belongs to, the same
    /// split the admin pages use. `admin` is an administrator only.
    #[must_use]
    pub fn gate(self) -> &'static str {
        match self {
            PaneId::Storage => "storage",
            PaneId::Apps => "apps",
            PaneId::Network => "network",
            PaneId::Backup => "backup",
            PaneId::Mesh
            | PaneId::Security
            | PaneId::Ai
            | PaneId::Advanced
            | PaneId::History
            | PaneId::About
            | PaneId::Computer => "admin",
            PaneId::Overview | PaneId::EdgeOverview | PaneId::EdgeSecrets => "signed-in",
        }
    }

    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            PaneId::Overview => "overview",
            PaneId::Computer => "computer",
            PaneId::EdgeOverview => "edge-overview",
            PaneId::EdgeSecrets => "edge-secrets",
            other => other.settings_id().unwrap_or(""),
        }
    }

    fn keys(self) -> (String, String, String) {
        match self {
            PaneId::Overview => (
                "shell.nav.overview".into(),
                "tui.overview.summary".into(),
                "tui.overview.keywords".into(),
            ),
            PaneId::EdgeOverview => (
                "shell.nav.overview".into(),
                "tui.edge.overviewSummary".into(),
                "tui.edge.overviewKeywords".into(),
            ),
            PaneId::Computer => (
                "tui.computer.pane".into(),
                "tui.computer.summary".into(),
                "tui.computer.keywords".into(),
            ),
            PaneId::EdgeSecrets => (
                "tui.edge.secrets".into(),
                "tui.edge.secretsSummary".into(),
                "tui.edge.secretsKeywords".into(),
            ),
            other => {
                let id = other.settings_id().unwrap_or_default();
                (
                    format!("settings.panes.{id}.label"),
                    format!("settings.panes.{id}.summary"),
                    format!("settings.panes.{id}.keywords"),
                )
            }
        }
    }

    #[must_use]
    pub fn label(self) -> String {
        t(&self.keys().0)
    }

    /// The reads this pane draws from.
    #[must_use]
    pub fn needs(self) -> &'static [Read] {
        match self {
            PaneId::Overview => &[
                Read::Health,
                Read::Box(Ask::BoxState),
                Read::Box(Ask::BoxStatus),
                Read::Box(Ask::Storage),
                Read::Box(Ask::AppsList),
            ],
            PaneId::Storage => &[Read::Box(Ask::Storage), Read::Box(Ask::StorageDisks)],
            PaneId::Mesh | PaneId::Network => &[Read::Box(Ask::EdgeStatus)],
            PaneId::Apps => &[Read::Box(Ask::AppsList)],
            PaneId::History => &[Read::Box(Ask::ConfigHistory)],
            PaneId::Backup => &[Read::Box(Ask::BackupStatus)],
            PaneId::EdgeOverview => &[Read::EdgeOverview],
            PaneId::EdgeSecrets => &[Read::EdgeSecrets],
            _ => &[],
        }
    }

    fn english_keywords(self) -> Vec<&'static str> {
        match self {
            PaneId::Overview => vec!["home", "status", "apps", "health"],
            PaneId::EdgeOverview => vec!["tenants", "heartbeat", "boxes", "reconcile", "health"],
            PaneId::EdgeSecrets => vec!["secrets", "credentials", "usdc", "seal", "keys"],
            PaneId::Computer => vec![
                "computer", "laptop", "device", "files", "webdav", "git", "clone", "setup",
            ],
            other => keywords::PANE_KEYWORDS
                .iter()
                .find(|(id, _)| Some(*id) == other.settings_id())
                .map_or_default(|(_, words)| words.to_vec()),
        }
    }

    /// The web UI's `paneMatches`: every term must match the pane's name,
    /// summary or keywords in the language on screen or in English, accents
    /// folded.
    pub fn matches(self, search: &str) -> bool {
        let terms: Vec<String> = i18n::fold(search)
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if terms.is_empty() {
            return true;
        }
        let (label, summary, words) = self.keys();
        let english = |k: &str| i18n::template(k, &[], Locale::En);
        let haystack = i18n::fold(
            &[
                t(&label),
                t(&summary),
                t(&words),
                english(&label),
                english(&summary),
                self.english_keywords().join(" "),
            ]
            .join(" "),
        );
        terms.iter().all(|term| haystack.contains(term.as_str()))
    }
}

/// What a pane is built from.
pub struct Ctx<'a> {
    pub host: &'a HostRecord,
    pub res: &'a Resources,
    pub form: &'a Form,
    /// Unix seconds, for "ago".
    pub now: f64,
    /// The computer this client runs on, for its own pane.
    pub local: &'a Local,
}

/// What the This computer pane shows: whether each of the two is set up
/// here. `available` is false when the screen was opened without the
/// computer's keychain.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Local {
    pub available: bool,
    pub device: String,
    pub cloud: Option<crate::computer::Credential>,
    pub git: Option<crate::computer::Credential>,
}

#[must_use]
pub fn build(pane: PaneId, ctx: &Ctx<'_>, cols: usize) -> PaneModel {
    match pane {
        PaneId::Overview => ctx.overview(cols),
        PaneId::Storage => storage(ctx, cols),
        PaneId::Mesh => ctx.mesh(),
        PaneId::Apps => apps(ctx),
        PaneId::Network => network(ctx),
        PaneId::Security => security(ctx),
        PaneId::Ai => ai(ctx),
        PaneId::Advanced => ctx.advanced(),
        PaneId::History => ctx.history(),
        PaneId::Backup => ctx.backup(),
        PaneId::About => ctx.about(),
        PaneId::Computer => computer(ctx),
        PaneId::EdgeOverview => ctx.edge_overview(cols),
        PaneId::EdgeSecrets => ctx.edge_secrets(),
    }
}

// ── Little helpers ──────────────────────────────────────────────────────

pub(crate) fn str_of(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.is_empty())
}

fn loading_section(key: &str, resource: &Resource) -> Option<Section> {
    match resource {
        Resource::Loading => Some(
            Section::new(key)
                .row(Row::new(format!("{key}-loading"), t("tui.loading")).tone(Tone::Muted)),
        ),
        Resource::Error { message, .. } => {
            Some(Section::new(key).notice(Tone::Crit, Some(t("tui.couldNotRead")), message.clone()))
        }
        Resource::Ok(_) => None,
    }
}

fn form_loading(form: &Form) -> Option<Vec<Section>> {
    if let Some(error) = &form.load_error {
        return Some(vec![Section::new("form-error").notice(
            Tone::Crit,
            Some(t("tui.couldNotRead")),
            error.clone(),
        )]);
    }
    if !form.ready() {
        return Some(vec![Section::new("form-loading")
            .row(Row::new("loading", t("tui.loading")).tone(Tone::Muted))]);
    }
    None
}

/// A meter, the web UI's capacity bar: filled is yours, hatched is lent.
#[must_use]
pub fn meter(cols: usize, used: f64, lent: f64, total: f64) -> Vec<Span> {
    let room = cols.max(10);
    let used_cells = ((used.min(total) / total) * room.float())
        .round()
        .saturating_usize();
    let lent_cells = (room - used_cells.min(room)).min(
        ((lent.max(0.0) / total) * room.float())
            .round()
            .saturating_usize(),
    );
    vec![
        Span::new("█".repeat(used_cells.min(room)), C::Accent),
        Span::new("▒".repeat(lent_cells), C::Accent),
        Span::new(
            "░".repeat(room.saturating_sub(used_cells + lent_cells)),
            C::Line,
        ),
    ]
}

fn short(sha: &str) -> String {
    sha.chars().take(7).collect()
}

fn join_nonempty(parts: &[String], sep: &str) -> String {
    parts
        .iter()
        .filter(|s| !s.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(sep)
}

fn phase_key(phase: &str) -> &'static str {
    match phase {
        "installing" => "install.phase.installing",
        "removing" => "install.phase.removing",
        "failed" => "install.phase.failed",
        _ => "install.phase.running",
    }
}

// ── The compute window (admin-ui/app/src/screens/settings/window.ts) ──────

fn minutes_of(hhmm: &str) -> Option<u32> {
    if !super::form::is_valid_time(hhmm) {
        return None;
    }
    let h: u32 = hhmm[..2].parse().ok()?;
    let m: u32 = hhmm[3..].parse().ok()?;
    Some(h * 60 + m)
}

fn spans_of(start: u32, end: u32) -> Vec<(u32, u32)> {
    use std::cmp::Ordering;
    match start.cmp(&end) {
        Ordering::Equal => vec![],
        Ordering::Less => vec![(start, end)],
        Ordering::Greater => vec![(start, 1440), (0, end)],
    }
}

#[must_use]
pub fn describe_window(start_hhmm: &str, end_hhmm: &str) -> String {
    let (Some(start), Some(end)) = (minutes_of(start_hhmm), minutes_of(end_hhmm)) else {
        return t("settings.window.notSet");
    };
    if start == end {
        return t("settings.window.nothing");
    }
    let total: u32 = spans_of(start, end).iter().map(|(f, to)| to - f).sum();
    let length = if total.is_multiple_of(60) && total >= 60 {
        tr!("settings.format.hours", count = total / 60)
    } else {
        tr!("settings.format.minutes", count = total)
    };
    let key = if start > end {
        "settings.window.sharedWraps"
    } else {
        "settings.window.shared"
    };
    tr!(key, start = start_hhmm, end = end_hhmm, length = length)
}

/// The 24-hour strip, one cell per hour, lent hours in the accent.
fn hour_strip(start_hhmm: &str, end_hhmm: &str, muted: bool) -> Vec<Vec<Span>> {
    let spans = match (minutes_of(start_hhmm), minutes_of(end_hhmm)) {
        (Some(s), Some(e)) => spans_of(s, e),
        _ => vec![],
    };
    let mut cells = Vec::new();
    let mut labels = Vec::new();
    for hour in 0..24u32 {
        let (h0, h1) = (hour * 60, hour * 60 + 60);
        let covered: u32 = spans
            .iter()
            .map(|(f, to)| (*to).min(h1).saturating_sub((*f).max(h0)))
            .sum();
        let colour = if muted { C::Faint } else { C::Accent };
        cells.push(match covered {
            0 => Span::new("░░ ", C::Line),
            1..=59 => Span::new("▒▒ ", colour),
            _ => Span::new("██ ", colour),
        });
        labels.push(Span::new(
            if hour % 3 == 0 {
                format!("{hour:02} ")
            } else {
                "   ".into()
            },
            C::Faint,
        ));
    }
    vec![cells, labels]
}

// ── Storage ──────────────────────────────────────────────────────────────

fn settings_base(pane: PaneId) -> PaneModel {
    let id = pane.settings_id().unwrap_or_default();
    PaneModel::new(
        t(&format!("settings.panes.{id}.label")),
        t(&format!("settings.panes.{id}.summary")),
    )
}

fn storage(ctx: &Ctx<'_>, cols: usize) -> PaneModel {
    let base = settings_base(PaneId::Storage);
    let resource = ctx.res.get(Read::Box(Ask::Storage));
    if let Some(waiting) = loading_section("storage", resource) {
        return base.with(vec![waiting]);
    }
    let facts = resource.data().cloned().unwrap_or_default();
    let total = facts["totalBytes"].as_f64();
    let measured = total.filter(|t| *t > 0.0);
    let used = facts["usedBytes"].as_f64().unwrap_or(0.0);
    let reserve = facts["reserveBytes"].as_f64();
    let has_reserve = reserve.is_some_and(|r| r > 0.0);
    let spent = reserve == Some(0.0);

    let meter_lines = match measured {
        Some(total) => vec![
            meter(cols.saturating_sub(8), used, 0.0, total),
            vec![
                Span::new("█ ", C::Accent),
                Span::new(format!("{} ", t("settings.capacity.yours")), C::Muted),
                Span::new(format_bytes(Some(used)), C::Ink),
                Span::new("   ░ ", C::Line),
                Span::new(format!("{} ", t("settings.capacity.free")), C::Muted),
                Span::new(format_bytes(Some((total - used).max(0.0))), C::Ink),
                Span::new(
                    format!(
                        "   {}",
                        tr!("settings.capacity.total", total = format_bytes(Some(total)))
                    ),
                    C::Muted,
                ),
            ],
        ],
        None => vec![vec![Span::new(t("settings.capacity.noSize"), C::Muted)]],
    };
    let dialog = match reserve {
        None => t("panes.storage.dialogUnknown"),
        Some(r) => tr!("panes.storage.dialogAdds", size = format_bytes(Some(r))),
    };
    let mut sections = vec![Section::new("disk")
        .title(t("panes.storage.disk"))
        .rows(vec![
            Row::new(
                "meter",
                tr!(
                    "settings.capacity.label",
                    used = format_bytes(Some(used)),
                    lent = format_bytes(Some(0.0)),
                    free = format_bytes(measured.map(|t| (t - used).max(0.0))),
                    total = format_bytes(total)
                ),
            )
            .extra(meter_lines),
            Row::new("reserve", t("panes.storage.held.title"))
                .detail(t(if spent {
                    "panes.storage.held.spent"
                } else {
                    "panes.storage.held.detail"
                }))
                .value(match reserve {
                    None => t("panes.storage.notReported"),
                    Some(r) => format_bytes(Some(r)),
                })
                .control(Control::Run {
                    label: t(if spent {
                        "panes.storage.reserveUsed"
                    } else {
                        "panes.storage.useReserve"
                    }),
                    disabled: !has_reserve,
                    confirm: Some(Confirm::Ready(ConfirmSpec {
                        title: t("panes.storage.dialogTitle"),
                        body: vec![format!("{dialog} {}", t("panes.storage.dialogTail"))],
                        confirm: t("panes.storage.useIt"),
                        cancel: t("panes.storage.cancel"),
                    })),
                    job: Some(Job::Grow),
                }),
        ])
        .caption(t("panes.storage.diskCaption"))];
    sections.push(add_disk_section(ctx));
    base.with(sections)
}

/// One row per disk: a blank one takes its name typed back (the box checks
/// it again and re-reads the disk); any other says why it is not offered.
fn add_disk_section(ctx: &Ctx<'_>) -> Section {
    let found = ctx.res.get(Read::Box(Ask::StorageDisks));
    if let Some(section) = loading_section("add-disk", found) {
        return section.title(t("panes.storage.addDisk.title"));
    }
    let disks = found.data().cloned().unwrap_or_default();
    let rows: Vec<Row> = disks["disks"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| {
            let name = d["name"].as_str().unwrap_or("-").to_string();
            let path = d["path"].as_str().unwrap_or("").to_string();
            let blank = d["blank"] == Value::Bool(true);
            let size = format_bytes(d["sizeBytes"].as_f64());
            let row = Row::new(format!("disk-{name}"), format!("{name} · {size}"));
            if blank {
                row.detail(t("panes.storage.addDisk.warning.body"))
                    .control(Control::Edit {
                        value: String::new(),
                        prompt: tr!("panes.storage.addDisk.type", name = name.clone()),
                        masked: false,
                        disabled: false,
                        target: EditTarget::AddDisk(path),
                    })
            } else {
                row.detail(
                    d["reason"]
                        .as_str()
                        .map_or_else(|| t("panes.storage.addDisk.notBlank"), str::to_string),
                )
            }
        })
        .collect();
    let title = t("panes.storage.addDisk.title");
    let rows = if rows.is_empty() {
        vec![Row::new("disk-none", t("panes.storage.addDisk.none"))]
    } else {
        rows
    };
    Section::new("add-disk").title(title).rows(rows)
}

fn spinner(now: f64) -> &'static str {
    const FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let tick = (now * 8.0).floor().to_i64().unwrap_or(0);
    let count = i64::try_from(FRAMES.len()).unwrap_or(1);
    FRAMES[usize::try_from(tick.rem_euclid(count)).unwrap_or(0)]
}

fn discovery_of(e: &Value) -> &str {
    if e["edgeless"] == Value::Bool(true) {
        return "none";
    }
    match e["discovery"]["state"].as_str() {
        Some(state) => state,
        None if e["reachable"] == Value::Bool(true) => "found",
        None if e["checkedAt"].is_null() => "searching",
        _ => "none",
    }
}

fn last_looked_at(e: &Value) -> Option<f64> {
    e["discovery"]["lastLookedAt"]
        .as_f64()
        .or_else(|| e["checkedAt"].as_f64())
}

fn signal_bars(ms: Option<u64>) -> &'static str {
    match ms {
        Some(n) if n < 20 => "▂▄▆█",
        Some(n) if n < 50 => "▂▄▆ ",
        Some(n) if n < 150 => "▂▄  ",
        Some(_) => "▂   ",
        None => "    ",
    }
}

fn gateway_row(found: &Value, in_use: bool, preferred: bool) -> Row {
    let official = found["official"] == Value::Bool(true);
    let url = found["url"].as_str().unwrap_or("-").to_string();
    let name = found["member"]
        .as_str()
        .or_else(|| found["name"].as_str())
        .unwrap_or(&url);
    let mark = if in_use || official { "✓" } else { "!" };
    let latency = found["latencyMs"].as_u64();
    let version = found["version"].as_str().unwrap_or("");
    let via = t(if found["source"] == "configured" {
        "panes.mesh.edge.viaInternet"
    } else {
        "panes.mesh.edge.viaLan"
    });
    let body = [
        format!("{} {url}", t("panes.mesh.edge.address")),
        if version.is_empty() {
            format!(
                "{} {}",
                t("panes.mesh.edge.version"),
                t("panes.mesh.edge.versionUnknown")
            )
        } else {
            format!("{} {version}", t("panes.mesh.edge.version"))
        },
        match latency {
            Some(ms) => tr!("panes.mesh.edge.latencyMs", ms = ms),
            None => format!(
                "{} {}",
                t("panes.mesh.edge.latency"),
                t("panes.mesh.edge.versionUnknown")
            ),
        },
    ];
    let action = if preferred {
        t("panes.mesh.edge.forget")
    } else {
        t("panes.mesh.edge.connect")
    };
    let url_for_job = url.clone();
    Row::new(format!("edge-{url}"), format!("{mark} {name}"))
        .detail(format!("{via} · {url}"))
        .value(if in_use {
            t("panes.mesh.edge.connected")
        } else {
            format!("{} {via}", signal_bars(latency))
        })
        .tone(if in_use { Tone::Ok } else { Tone::Ink })
        .control(Control::Run {
            label: t("panes.mesh.edge.info"),
            disabled: false,
            confirm: Some(Confirm::Ready(ConfirmSpec {
                title: name.to_string(),
                body: body.into_iter().collect(),
                confirm: action,
                cancel: t("tui.cancel"),
            })),
            job: Some(Job::SetEdgePath {
                url: if preferred { None } else { Some(url_for_job) },
            }),
        })
}

/// What the box last found when it looked for an edge gateway: the Mesh
/// pane's first group, as a Wi-Fi-style list.
fn edge_status_section(edge: &Resource, now: f64) -> Section {
    let looking = match edge {
        Resource::Loading => true,
        Resource::Ok(e) => discovery_of(e) == "searching",
        Resource::Error { .. } => false,
    };
    let title = if looking {
        format!("{} {}", spinner(now), t("panes.mesh.edge.listTitle"))
    } else {
        t("panes.mesh.edge.listTitle")
    };
    let section = Section::new("edge").title(title);
    match edge {
        Resource::Error { message, .. } => {
            section.row(Row::new("edge-none", t("panes.mesh.edge.unknown")).detail(message.clone()))
        }
        Resource::Loading => section.row(
            Row::new("edge-searching", t("panes.mesh.edge.looking"))
                .detail(t("panes.mesh.edge.searchingDetail"))
                .value(spinner(now))
                .tone(Tone::Accent),
        ),
        Resource::Ok(e) if e["edgeless"] == Value::Bool(true) => section.row(
            Row::new("edge-edgeless", t("panes.mesh.edge.edgeless"))
                .detail(t("panes.mesh.edge.edgelessDetail"))
                .value(t("panes.mesh.edge.edgelessValue")),
        ),
        Resource::Ok(e) if discovery_of(e) == "found" || e["reachable"] == Value::Bool(true) => {
            let connected = e["path"]["url"].as_str();
            let preferred = e["preferredUrl"].as_str();
            let list = e["edges"].as_array().map_or(&[][..], Vec::as_slice);
            let mut rows: Vec<Row> = Vec::new();
            if let Some(url) = connected {
                if let Some(found) = list.iter().find(|g| g["url"].as_str() == Some(url)) {
                    rows.push(gateway_row(found, true, preferred == Some(url)));
                }
            }
            rows.push(Row::new("edge-available", t("panes.mesh.edge.available")).tone(Tone::Muted));
            let others: Vec<&Value> = list
                .iter()
                .filter(|g| connected.is_none_or(|u| g["url"].as_str() != Some(u)))
                .collect();
            if others.is_empty() {
                rows.push(Row::new("edge-empty", t("panes.mesh.edge.emptyAvailable")));
            } else {
                for found in others {
                    let url = found["url"].as_str();
                    rows.push(gateway_row(
                        found,
                        false,
                        preferred.is_some() && preferred == url,
                    ));
                }
            }
            section.rows(rows)
        }
        Resource::Ok(e) => {
            let looked = last_looked_at(e);
            let last =
                looked.map(|secs| tr!("panes.mesh.edge.lastLooked", time = format_unix(secs)));
            let why = if e["lanSearched"] == Value::Bool(true) {
                match str_of(&e["configuredUrl"]) {
                    None => t("panes.mesh.edge.noneDetail"),
                    Some(url) => tr!("panes.mesh.edge.noneTried", url = url),
                }
            } else {
                t("panes.mesh.edge.lanUnsearched")
            };
            let detail = match last {
                Some(at) => format!("{at}. {why}"),
                None => t("panes.mesh.edge.searchingDetail"),
            };
            section.row(
                Row::new("edge-searching", t("panes.mesh.edge.looking"))
                    .detail(detail)
                    .value(spinner(now))
                    .tone(Tone::Accent),
            )
        }
    }
}

// ── Apps ─────────────────────────────────────────────────────────────────

fn apps(ctx: &Ctx<'_>) -> PaneModel {
    let base = settings_base(PaneId::Apps);
    let mut sections = Vec::new();
    let apps = ctx.res.get(Read::Box(Ask::AppsList));
    let available = apps
        .data()
        .is_some_and(|a| a["available"] == Value::Bool(true));
    let records: Vec<&Value> = if available {
        apps.data()
            .and_then(|a| a["apps"].as_array())
            .map_or_default(|a| a.iter().collect())
    } else {
        Vec::new()
    };
    if let Resource::Error { message, .. } = apps {
        sections.push(
            Section::new("installed")
                .title(t("install.installed"))
                .notice(
                    Tone::Crit,
                    None,
                    tr!("install.listFailed", message = message.clone()),
                ),
        );
    } else if !records.is_empty() {
        let rows = records
            .iter()
            .map(|record| {
                let release = record["release"].as_str().unwrap_or("-");
                let phase = record["phase"].as_str().unwrap_or("running");
                let run_as = record["runAs"].as_str().unwrap_or("notshared");
                let mut detail = vec![tr!(
                    "install.madeHere",
                    title = record["title"].as_str().unwrap_or(release),
                    user = run_as
                )];
                if phase == "failed" {
                    detail.push(record["message"].as_str().unwrap_or_default().to_string());
                }
                if phase == "running" && !record["appPort"].is_null() {
                    let port = match &record["frontPort"] {
                        Value::Number(n) => n.to_string(),
                        other => other.as_str().unwrap_or("-").to_string(),
                    };
                    detail.push(format!("{}:{port}", host_name(&ctx.host.url)));
                }
                let mut row = Row::new(
                    format!("app-{release}"),
                    format!("{release}  ·  {}", t(phase_key(phase))),
                )
                .detail(join_nonempty(&detail, "\n"))
                .control(Control::Run {
                    label: t("install.remove"),
                    disabled: phase == "installing" || phase == "removing",
                    confirm: Some(Confirm::Ready(ConfirmSpec {
                        title: tr!("install.removeTitle", name = release),
                        body: vec![tr!(
                            "install.removeBody",
                            path = format!("/home/{run_as}/data/apps/{release}")
                        )],
                        confirm: t("install.removeConfirm"),
                        cancel: t("install.cancel"),
                    })),
                    job: Some(Job::RemoveApp(release.to_string())),
                });
                if phase == "failed" {
                    row = row.tone(Tone::Crit);
                }
                row
            })
            .collect();
        sections.push(
            Section::new("installed")
                .title(t("install.installed"))
                .rows(rows)
                .caption(t("install.installedCaption")),
        );
    }

    base.with(sections)
}

// ── Network ──────────────────────────────────────────────────────────────

fn network(ctx: &Ctx<'_>) -> PaneModel {
    let base = settings_base(PaneId::Network);
    if let Some(waiting) = form_loading(ctx.form) {
        return base.with(waiting);
    }
    let draft = ctx.form.draft.as_ref().expect("form is ready");
    let problems = ctx.form.problems();
    let mut called = Row::new("called", t("panes.network.called")).control(Control::Edit {
        value: draft.host_name.clone(),
        prompt: t("panes.network.called"),
        masked: false,
        disabled: false,
        target: EditTarget::Setting(SettingKey::HostName),
    });
    if let Some(p) = problems.host_name {
        called = called.detail(p).tone(Tone::Crit);
    }
    base.with(vec![
        Section::new("name")
            .title(t("panes.network.name"))
            .rows(vec![
                called,
                Row::new("reached", t("panes.network.reachedAt")).value(
                    if draft.host_name.is_empty() {
                        "-".to_string()
                    } else {
                        format!("{}.local", draft.host_name)
                    },
                ),
            ])
            .caption(t("panes.network.nameCaption")),
        Section::new("reach")
            .title(t("panes.network.reaching"))
            .rows(vec![{
                let edge = ctx.res.get(Read::Box(Ask::EdgeStatus)).data();
                let edgeless = edge.is_some_and(|e| e["edgeless"] == Value::Bool(true));
                let mut row =
                    Row::new("outside", t("panes.network.outside")).control(Control::Toggle {
                        on: draft.proxy_enable.on(),
                        disabled: edgeless && !draft.proxy_enable.on(),
                        key: SettingKey::ProxyEnable,
                    });
                if edgeless && !draft.proxy_enable.on() {
                    row = row.detail(t("panes.network.edgeless"));
                }
                row
            }])
            .caption(t("panes.network.reachCaption")),
    ])
}

// ── Security ─────────────────────────────────────────────────────────────

fn security(ctx: &Ctx<'_>) -> PaneModel {
    let base = settings_base(PaneId::Security);
    if let Some(waiting) = form_loading(ctx.form) {
        return base.with(waiting);
    }
    let draft = ctx.form.draft.as_ref().expect("form is ready");
    let switch = |key: SettingKey, name: &str| {
        Row::new(name, t(&format!("panes.security.{name}.title")))
            .detail(t(&format!("panes.security.{name}.detail")))
            .control(Control::Toggle {
                on: draft.get_bool(key),
                disabled: false,
                key,
            })
    };
    let mut section = Section::new("protections")
        .title(t("panes.security.group"))
        .rows(vec![
            switch(SettingKey::HardeningUsbguard, "usbguard"),
            switch(SettingKey::HardeningMalloc, "malloc"),
            switch(SettingKey::HardeningNosmt, "nosmt"),
        ])
        .caption(t("panes.security.caption"));
    if ctx.form.no_tpm() {
        section = section.notice(Tone::Warn, Some(t("ui.noTpm.title")), t("ui.noTpm.body"));
    }
    base.with(vec![section])
}

// ── AI: master switch and each feature's own toggle ──────────────────────

fn ai(ctx: &Ctx<'_>) -> PaneModel {
    let base = settings_base(PaneId::Ai);
    if let Some(waiting) = form_loading(ctx.form) {
        return base.with(waiting);
    }
    let master = ctx.form.extra_on("ai.disable");
    let switch = |name: &str, title: &str, detail: &str, gated: bool| {
        Row::new(name, t(title))
            .detail(if gated {
                t("settings.ai.needsMaster")
            } else {
                t(detail)
            })
            .control(Control::ExtraToggle {
                name: name.to_string(),
                on: ctx.form.extra_on(name),
                disabled: gated,
            })
    };
    base.with(vec![
        Section::new("master")
            .title(t("settings.ai.master.group"))
            .rows(vec![switch(
                "ai.disable",
                "settings.ai.master.title",
                "settings.ai.master.detail",
                false,
            )])
            .caption(t("settings.ai.master.caption")),
        Section::new("office")
            .title(t("settings.ai.office.group"))
            .rows(vec![switch(
                "ai.office.enable",
                "settings.ai.office.title",
                "settings.ai.office.detail",
                master,
            )]),
        Section::new("experimental")
            .title(t("settings.ai.experimental.group"))
            .rows(vec![
                switch(
                    "assistant.enable",
                    "settings.ai.assistant.title",
                    "settings.ai.assistant.detail",
                    master,
                ),
                switch(
                    "builder.enable",
                    "settings.ai.builder.title",
                    "settings.ai.builder.detail",
                    master,
                ),
                switch(
                    "tag.enable",
                    "settings.ai.tag.title",
                    "settings.ai.tag.detail",
                    master,
                ),
                switch(
                    "ai.review.enable",
                    "settings.ai.review.title",
                    "settings.ai.review.detail",
                    master,
                ),
                switch(
                    "ai.issues.enable",
                    "settings.ai.issues.title",
                    "settings.ai.issues.detail",
                    master,
                ),
                switch(
                    "calls.agent.enable",
                    "settings.ai.callsAgent.title",
                    "settings.ai.callsAgent.detail",
                    master,
                ),
                switch(
                    "cloud.photos.faces",
                    "settings.ai.faces.title",
                    "settings.ai.faces.detail",
                    master,
                ),
            ])
            .caption(t("settings.ai.experimental.caption")),
    ])
}

/// Pad a cell of a table, for the edge's tenant list.
pub(crate) fn cell(text: &str, n: usize) -> String {
    pad(text, n)
}

// ── This computer ──────────────────────────────────────────────────────────

fn computer(ctx: &Ctx<'_>) -> PaneModel {
    use crate::computer::Service;
    let mut model = PaneModel::new(t("tui.computer.pane"), t("tui.computer.summary"));
    let local = ctx.local;
    if !local.available {
        model.sections.push(Section::new("computer").notice(
            Tone::Warn,
            None,
            t("tui.computer.noKeychain"),
        ));
        return model;
    }
    let row = |key: &str, service: Service, done: &Option<crate::computer::Credential>| {
        let (title, detail) = match service {
            Service::Cloud => ("tui.computer.cloud", "tui.computer.cloudDetail"),
            Service::Repos => ("tui.computer.git", "tui.computer.gitDetail"),
        };
        let (detail, label) = match done {
            Some(c) => (
                tr!("tui.computer.setUpAt", location = &c.location),
                t("tui.computer.setUpAgain"),
            ),
            None => (
                format!("{} {}", t("tui.computer.notSetUp"), t(detail)),
                t("tui.computer.setUp"),
            ),
        };
        Row::new(key, t(title))
            .detail(detail)
            .control(Control::Run {
                label,
                disabled: false,
                confirm: None,
                job: Some(Job::SetUp(service)),
            })
    };
    model.sections.push(
        Section::new("computer")
            .rows(vec![
                row("cloud", Service::Cloud, &local.cloud),
                row("git", Service::Repos, &local.git),
            ])
            .caption(tr!("tui.computer.caption", device = &local.device)),
    );
    model
}
