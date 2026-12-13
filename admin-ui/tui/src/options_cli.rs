//! `losos options`, headless: read and change any `losos.*` option through
//! lososd, without editing Nix files. The box says everything needed at
//! GET /api/options (every declared `losos.*`, its editor kind, current
//! value, `set` literal, `danger`, `fixed`, `readOnly`, `hidden`) and
//! GET /api/settings (the twelve settings the box always writes); a change
//! is a POST /api/apply with the WHOLE new `modules/overrides.nix`, built
//! by `tui::form::build_overrides_nix`. The client check here is a
//! courtesy: lososd validates every line itself (`backend/src/options.rs`
//! `check_body`).
//!
//! Everything that decides anything is a pure function; `commands.rs` only
//! does the IO. VALUE is typed the friendly way and turned into a Nix
//! literal by the editor kind; any value containing `${` is always refused
//! (the file is evaluated as root). The literal rules mirror
//! `admin-ui/app/src/lib/option-value.ts` `fits`/`nixString` and lososd's
//! `fits`, so every client agrees.

use serde_json::Value;

use crate::problem::Problem;
use crate::tr;
use crate::tui::form::{
    build_overrides_nix, extras_of, is_valid_host_name, is_valid_time, nix_string, SettingKey,
    SettingValue, Settings, OWNED_NAMES,
};
use crate::tui::panes::describe_value;

/// `losos.` is optional on NAME; strip it.
pub fn normalize_name(name: &str) -> &str {
    name.strip_prefix("losos.").unwrap_or(name)
}

// ── The editor kind ──────────────────────────────────────────────────────

/// One option's editor, as `GET /api/options` describes it (`editor.kind`
/// plus its fields); unknown shapes read as opaque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Editor {
    Bool,
    Str {
        pattern: Option<String>,
        form: Option<String>,
    },
    Int {
        min: Option<i64>,
        max: Option<i64>,
    },
    Float,
    Enum {
        values: Vec<String>,
    },
    List,
    Nullable {
        inner: Box<Editor>,
    },
    Opaque {
        reason: String,
    },
}

impl Editor {
    pub fn from_json(v: &Value) -> Editor {
        let strings = |v: Option<&Value>| -> Vec<String> {
            v.and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        match v.get("kind").and_then(Value::as_str) {
            Some("bool") => Editor::Bool,
            Some("str") => Editor::Str {
                pattern: v.get("pattern").and_then(Value::as_str).map(str::to_string),
                form: v.get("form").and_then(Value::as_str).map(str::to_string),
            },
            Some("int") => Editor::Int {
                min: v.get("min").and_then(Value::as_i64),
                max: v.get("max").and_then(Value::as_i64),
            },
            Some("float") => Editor::Float,
            Some("enum") => Editor::Enum {
                values: strings(v.get("values")),
            },
            Some("list") => Editor::List,
            Some("nullable") => {
                Editor::Nullable {
                    inner: Box::new(v.get("inner").map(Editor::from_json).unwrap_or(
                        Editor::Opaque {
                            reason: "unknown".into(),
                        },
                    )),
                }
            }
            Some("opaque") => Editor::Opaque {
                reason: v
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            },
            _ => Editor::Opaque {
                reason: "unknown editor".into(),
            },
        }
    }

    /// The kind word, with bounds or choices.
    pub fn kind_word(&self) -> String {
        match self {
            Editor::Bool => "bool".into(),
            Editor::Str { .. } => "str".into(),
            Editor::Int { min, max } => match (min, max) {
                (Some(a), Some(b)) => format!("int (min {a}, max {b})"),
                (Some(a), None) => format!("int (min {a})"),
                (None, Some(b)) => format!("int (max {b})"),
                (None, None) => "int".into(),
            },
            Editor::Float => "float".into(),
            Editor::Enum { values } => format!("enum ({})", values.join(", ")),
            Editor::List => "list".into(),
            Editor::Nullable { inner } => format!("nullable {}", inner.kind_word()),
            Editor::Opaque { reason } => {
                if reason.is_empty() {
                    "opaque".into()
                } else {
                    format!("opaque ({reason})")
                }
            }
        }
    }
}

// ── A friendly value into one Nix literal ────────────────────────────────

/// Why a value does not fit the editor kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueError {
    /// `${` is never allowed: the file is evaluated as root.
    Interpolation,
    /// A line break or other control character.
    Control,
    Bool,
    Int,
    IntAtLeast(i64),
    IntAtMost(i64),
    IntBetween(i64, i64),
    Float,
    NotOneOf(Vec<String>),
    HostName,
    Time,
    Opaque(String),
}

impl ValueError {
    pub fn message(&self) -> String {
        match self {
            ValueError::Interpolation => tr!("tui.options.interpolation"),
            ValueError::Control => tr!("tui.options.control"),
            ValueError::Bool => tr!("tui.options.badBool"),
            ValueError::Int => tr!("tui.options.badInt"),
            ValueError::IntAtLeast(min) => tr!("tui.options.intAtLeast", min = *min),
            ValueError::IntAtMost(max) => tr!("tui.options.intAtMost", max = *max),
            ValueError::IntBetween(min, max) => {
                tr!("tui.options.intBetween", min = *min, max = *max)
            }
            ValueError::Float => tr!("tui.options.badFloat"),
            ValueError::NotOneOf(values) => tr!("tui.options.notOneOf", values = values.join(", ")),
            ValueError::HostName => tr!("tui.options.badHostName"),
            ValueError::Time => tr!("tui.options.badTime"),
            ValueError::Opaque(reason) => tr!("tui.options.opaqueValue", reason = reason),
        }
    }
}

/// Friendly `true/false/on/off/yes/no` (any case) into a bool.
pub fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "on" | "yes" => Some(true),
        "false" | "off" | "no" => Some(false),
        _ => None,
    }
}

fn bool_lit(b: bool) -> String {
    if b {
        "true".into()
    } else {
        "false".into()
    }
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

/// A decimal number, written with a point: `1` is accepted and written
/// `1.0`; `1.50` stays `1.50`; `1.`, `.5`, `1e3`, `nan`, `inf` are refused
/// (Nix's `isFloat` is false without a point; lososd checks the same shape).
pub fn normalize_float(value: &str) -> Result<String, ValueError> {
    let s = value.trim();
    let body = s.strip_prefix('-').unwrap_or(s);
    if body.is_empty() {
        return Err(ValueError::Float);
    }
    match body.split_once('.') {
        Some((a, b)) => {
            if is_digits(a) && is_digits(b) {
                Ok(s.to_string())
            } else {
                Err(ValueError::Float)
            }
        }
        None => {
            if is_digits(body) {
                Ok(format!("{s}.0"))
            } else {
                Err(ValueError::Float)
            }
        }
    }
}

/// Comma-separated items; whitespace trimmed, empty items dropped, an
/// empty string is `[ ]`.
pub fn split_list(value: &str) -> Vec<String> {
    if value.trim().is_empty() {
        return Vec::new();
    }
    value
        .split(',')
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

/// `[ "a" "b" ]`, `[ ]` when empty; items are quoted with `nix_string`.
pub fn list_literal(items: &[String]) -> String {
    if items.is_empty() {
        "[ ]".into()
    } else {
        format!(
            "[ {} ]",
            items
                .iter()
                .map(|i| nix_string(i))
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}

/// VALUE, friendly, into one Nix literal of the editor's kind. Any value
/// containing `${` is refused whatever the kind.
pub fn value_to_literal(editor: &Editor, value: &str) -> Result<String, ValueError> {
    if value.contains("${") {
        return Err(ValueError::Interpolation);
    }
    // One line per option in overrides.nix: a line break or other control
    // character would let a value start a second line.
    if value.chars().any(char::is_control) {
        return Err(ValueError::Control);
    }
    match editor {
        Editor::Bool => parse_bool(value).map(bool_lit).ok_or(ValueError::Bool),
        Editor::Int { min, max } => {
            let n: i64 = value.trim().parse().map_err(|_| ValueError::Int)?;
            if min.is_some_and(|m| n < m) || max.is_some_and(|m| n > m) {
                return Err(match (min, max) {
                    (Some(a), Some(b)) => ValueError::IntBetween(*a, *b),
                    (Some(a), None) => ValueError::IntAtLeast(*a),
                    (None, Some(b)) => ValueError::IntAtMost(*b),
                    (None, None) => ValueError::Int,
                });
            }
            Ok(n.to_string())
        }
        Editor::Float => normalize_float(value),
        Editor::Str { .. } => Ok(nix_string(value)),
        Editor::Enum { values } => {
            if values.iter().any(|v| v == value) {
                Ok(nix_string(value))
            } else {
                Err(ValueError::NotOneOf(values.clone()))
            }
        }
        Editor::List => Ok(list_literal(&split_list(value))),
        Editor::Nullable { inner } => {
            if value == "null" {
                Ok("null".into())
            } else {
                value_to_literal(inner, value)
            }
        }
        Editor::Opaque { reason } => Err(ValueError::Opaque(reason.clone())),
    }
}

// ── The option document ──────────────────────────────────────────────────

/// One declared option, from `GET /api/options`.
#[derive(Debug, Clone)]
pub struct OptionDoc {
    pub name: String,
    pub editor: Editor,
    pub description: String,
    pub default_text: Option<String>,
    pub current: Value,
    pub danger: bool,
    pub fixed: Option<String>,
    pub read_only: bool,
    pub hidden: bool,
    pub set: Option<String>,
    pub nix_type: String,
}

impl OptionDoc {
    fn from_json(v: &Value) -> Option<OptionDoc> {
        Some(OptionDoc {
            name: v.get("name")?.as_str()?.to_string(),
            editor: Editor::from_json(v.get("editor").unwrap_or(&Value::Null)),
            description: v
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            default_text: v
                .get("defaultText")
                .and_then(Value::as_str)
                .map(str::to_string),
            current: v.get("current").cloned().unwrap_or(Value::Null),
            danger: v.get("danger").and_then(Value::as_bool).unwrap_or(false),
            fixed: v.get("fixed").and_then(Value::as_str).map(str::to_string),
            read_only: v.get("readOnly").and_then(Value::as_bool).unwrap_or(false),
            hidden: v.get("hidden").and_then(Value::as_bool).unwrap_or(false),
            set: v.get("set").and_then(Value::as_str).map(str::to_string),
            nix_type: v
                .get("nixType")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
        })
    }
}

/// The stray `losos.*` lines in `overrides.nix`, `(key, literal)`.
pub fn stray_of(options: &Value) -> Vec<(String, String)> {
    options
        .get("stray")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| {
            Some((
                s.get("key")?.as_str()?.to_string(),
                s.get("value")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            ))
        })
        .collect()
}

/// `GET /api/options` says the document is available.
pub fn available(options: &Value) -> bool {
    options
        .get("available")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

pub fn find_option(options: &Value, name: &str) -> Option<OptionDoc> {
    options
        .get("options")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(OptionDoc::from_json)
        .find(|o| o.name == name)
}

// ── The twelve owned names ───────────────────────────────────────────────

/// A `losos.*` name the settings always write; it lives in `Settings`, not
/// in extras.
pub fn is_owned(name: &str) -> bool {
    OWNED_NAMES.contains(&name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OwnedKind {
    Bool,
    HostName,
    Time,
}

fn owned(name: &str) -> Option<(SettingKey, OwnedKind)> {
    Some(match name {
        "sharingMyStorage" => (SettingKey::SharingMyStorage, OwnedKind::Bool),
        "hostName" => (SettingKey::HostName, OwnedKind::HostName),
        "gpu.enable" => (SettingKey::GpuEnable, OwnedKind::Bool),
        "edgeGateway.tunnel.enable" => (SettingKey::ProxyEnable, OwnedKind::Bool),
        "cluster.enable" => (SettingKey::ClusterEnable, OwnedKind::Bool),
        "cluster.shareCompute" => (SettingKey::ShareCompute, OwnedKind::Bool),
        "cluster.computeWindow.start" => (SettingKey::ComputeWindowStart, OwnedKind::Time),
        "cluster.computeWindow.end" => (SettingKey::ComputeWindowEnd, OwnedKind::Time),
        "hardening.apparmor" => (SettingKey::HardeningApparmor, OwnedKind::Bool),
        "hardening.malloc" => (SettingKey::HardeningMalloc, OwnedKind::Bool),
        "hardening.nosmt" => (SettingKey::HardeningNosmt, OwnedKind::Bool),
        "hardening.usbguard" => (SettingKey::HardeningUsbguard, OwnedKind::Bool),
        _ => return None,
    })
}

// ── Refusals before sending ──────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Unavailable,
    UnknownOption { name: String },
    Fixed { name: String, owner: String },
    ReadOnly { name: String },
    Opaque { name: String, reason: String },
    StrayPresent { key: String },
    UnsetOwned { name: String },
    Value { name: String, error: ValueError },
}

impl Refusal {
    pub fn problem(&self) -> Problem {
        let code = "losos::options";
        match self {
            Refusal::Unavailable => Problem::new(code, tr!("tui.options.unavailable")),
            Refusal::UnknownOption { name } => {
                Problem::new(code, tr!("tui.options.unknownOption", name = name))
            }
            Refusal::Fixed { name, owner } => {
                Problem::new(code, tr!("tui.options.fixed", name = name, owner = owner))
            }
            Refusal::ReadOnly { name } => {
                Problem::new(code, tr!("tui.options.readOnly", name = name))
            }
            Refusal::Opaque { name, reason } => Problem::new(
                code,
                tr!("tui.options.opaque", name = name, reason = reason),
            ),
            Refusal::StrayPresent { key } => {
                Problem::new(code, tr!("tui.options.strayPresent", key = key))
            }
            Refusal::UnsetOwned { name } => {
                Problem::new(code, tr!("tui.options.unsetOwned", name = name))
            }
            Refusal::Value { name, error } => {
                Problem::new(code, format!("losos.{name}: {}", error.message()))
            }
        }
    }
}

fn check_writable(name: &str, doc: &OptionDoc) -> Result<(), Refusal> {
    if let Some(owner) = &doc.fixed {
        return Err(Refusal::Fixed {
            name: name.to_string(),
            owner: owner.clone(),
        });
    }
    if let Editor::Opaque { reason } = &doc.editor {
        return Err(Refusal::Opaque {
            name: name.to_string(),
            reason: reason.clone(),
        });
    }
    if doc.read_only {
        return Err(Refusal::ReadOnly {
            name: name.to_string(),
        });
    }
    Ok(())
}

// ── Bodies ───────────────────────────────────────────────────────────────

/// The `modules/overrides.nix` body as it is now, reconstructed exactly
/// the way `tui::form` writes it.
pub fn current_body(settings: &Settings, options: &Value) -> String {
    build_overrides_nix(settings, &extras_of(options))
}

/// Nothing changed: the new body equals the current one.
pub fn body_unchanged(new_body: &str, current: &str) -> bool {
    new_body == current
}

/// A `set`/`unset` ready to POST: the whole new body, plus what the
/// command needs to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub name: String,
    pub current_body: String,
    pub new_body: String,
    /// `danger` on the option: ask before rebuilding.
    pub danger: bool,
}

impl Change {
    pub fn unchanged(&self) -> bool {
        body_unchanged(&self.new_body, &self.current_body)
    }
}

fn stray_blocking(options: &Value, name: &str, unset: bool) -> Result<(), Refusal> {
    for (key, _) in stray_of(options) {
        if unset && key == name {
            continue;
        }
        return Err(Refusal::StrayPresent { key });
    }
    Ok(())
}

/// `losos options set NAME VALUE`, everything decided before any POST.
pub fn plan_set(
    options: &Value,
    settings: &Settings,
    name: &str,
    value: &str,
) -> Result<Change, Refusal> {
    let name = normalize_name(name);
    if !available(options) {
        return Err(Refusal::Unavailable);
    }
    // Any value containing `${` is always refused; the file is evaluated as root.
    if value.contains("${") {
        return Err(Refusal::Value {
            name: name.to_string(),
            error: ValueError::Interpolation,
        });
    }
    let doc = find_option(options, name);
    let owned = owned(name);
    if doc.is_none() && owned.is_none() {
        return Err(Refusal::UnknownOption {
            name: name.to_string(),
        });
    }
    // Any stray line blocks a set; it must be removed first.
    stray_blocking(options, name, false)?;
    if let Some(doc) = &doc {
        check_writable(name, doc)?;
    }

    let current = current_body(settings, options);
    let extras = extras_of(options);

    if let Some((key, kind)) = owned {
        // An owned name changes the Settings field, never an extra line.
        let mut s = settings.clone();
        match kind {
            OwnedKind::Bool => {
                let editor = doc.as_ref().map(|d| &d.editor).unwrap_or(&Editor::Bool);
                let lit = value_to_literal(editor, value).map_err(|e| Refusal::Value {
                    name: name.to_string(),
                    error: e,
                })?;
                s.set(key, SettingValue::Bool(lit == "true"));
            }
            OwnedKind::HostName => {
                if !is_valid_host_name(value) {
                    return Err(Refusal::Value {
                        name: name.to_string(),
                        error: ValueError::HostName,
                    });
                }
                s.set(key, SettingValue::Text(value.to_string()));
            }
            OwnedKind::Time => {
                if !is_valid_time(value) {
                    return Err(Refusal::Value {
                        name: name.to_string(),
                        error: ValueError::Time,
                    });
                }
                s.set(key, SettingValue::Text(value.to_string()));
            }
        }
        let new_body = build_overrides_nix(&s, &extras);
        return Ok(Change {
            name: name.to_string(),
            current_body: current,
            new_body,
            danger: doc.as_ref().is_some_and(|d| d.danger),
        });
    }

    let Some(doc) = doc else {
        return Err(Refusal::UnknownOption {
            name: name.to_string(),
        });
    };
    let literal = value_to_literal(&doc.editor, value).map_err(|e| Refusal::Value {
        name: name.to_string(),
        error: e,
    })?;
    let mut extras = extras;
    extras.retain(|(n, _)| n != name);
    extras.push((name.to_string(), literal));
    let new_body = build_overrides_nix(settings, &extras);
    Ok(Change {
        name: name.to_string(),
        current_body: current,
        new_body,
        danger: doc.danger,
    })
}

/// `losos options unset NAME`, everything decided before any POST. Unset
/// means use the default: remove the line, never write the default value.
pub fn plan_unset(options: &Value, settings: &Settings, name: &str) -> Result<Change, Refusal> {
    let name = normalize_name(name);
    if !available(options) {
        return Err(Refusal::Unavailable);
    }
    // The twelve the settings page always writes cannot be unset.
    if is_owned(name) {
        return Err(Refusal::UnsetOwned {
            name: name.to_string(),
        });
    }
    let doc = find_option(options, name);
    let stray = stray_of(options).iter().any(|(k, _)| k == name);
    if doc.is_none() && !stray {
        return Err(Refusal::UnknownOption {
            name: name.to_string(),
        });
    }
    // Any stray line blocks; the one being removed is fine.
    stray_blocking(options, name, true)?;
    if let Some(doc) = &doc {
        check_writable(name, doc)?;
    }

    let current = current_body(settings, options);
    let mut extras = extras_of(options);
    extras.retain(|(n, _)| n != name);
    let new_body = build_overrides_nix(settings, &extras);
    Ok(Change {
        name: name.to_string(),
        current_body: current,
        new_body,
        danger: doc.as_ref().is_some_and(|d| d.danger),
    })
}

// ── list and get ─────────────────────────────────────────────────────────

fn marker(set: bool, danger: bool, fixed: bool) -> String {
    let mut marks = Vec::new();
    if set {
        marks.push(tr!("tui.options.markerSet"));
    }
    if danger {
        marks.push(tr!("tui.options.markerCareful"));
    }
    if fixed {
        marks.push(tr!("tui.options.markerFixed"));
    }
    if marks.is_empty() {
        String::new()
    } else {
        format!("  [{}]", marks.join(", "))
    }
}

fn matches_filter(name: &str, filter: Option<&str>) -> bool {
    match filter {
        None => true,
        Some(f) => {
            let f = f.trim().to_ascii_lowercase();
            name.to_ascii_lowercase().contains(&f)
                || format!("losos.{name}").to_ascii_lowercase().contains(&f)
        }
    }
}

/// `losos options list`: one line per non-hidden option
/// `losos.<name> = <current>` plus markers, then the stray lines.
pub fn list_lines(options: &Value, filter: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    if available(options) {
        for v in options
            .get("options")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(doc) = OptionDoc::from_json(v) else {
                continue;
            };
            if doc.hidden {
                continue;
            }
            if !matches_filter(&doc.name, filter) {
                continue;
            }
            let editor_json = v.get("editor").cloned().unwrap_or(Value::Null);
            let value = describe_value(&editor_json, &doc.current);
            out.push(format!(
                "losos.{} = {}{}",
                doc.name,
                value,
                marker(doc.set.is_some(), doc.danger, doc.fixed.is_some())
            ));
        }
    }
    out.extend(stray_lines(options));
    out
}

/// The stray lines, `losos.<key> = <literal>`.
pub fn stray_lines(options: &Value) -> Vec<String> {
    stray_of(options)
        .iter()
        .map(|(key, value)| {
            format!(
                "losos.{key} = {value}  [{}]",
                tr!("tui.options.markerStray")
            )
        })
        .collect()
}

/// `losos options get NAME`.
pub fn get_lines(options: &Value, name: &str) -> Result<Vec<String>, Refusal> {
    let name = normalize_name(name);
    if !available(options) {
        return Err(Refusal::Unavailable);
    }
    let raw = options
        .get("options")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|v| v.get("name").and_then(Value::as_str) == Some(name))
        .cloned();
    let doc =
        raw.as_ref()
            .and_then(OptionDoc::from_json)
            .ok_or_else(|| Refusal::UnknownOption {
                name: name.to_string(),
            })?;
    let editor_json = raw
        .as_ref()
        .and_then(|v| v.get("editor").cloned())
        .unwrap_or(Value::Null);
    let mut lines = vec![
        format!("{} losos.{}", tr!("tui.options.labelName"), doc.name),
        format!(
            "{} {}",
            tr!("tui.options.labelValue"),
            describe_value(&editor_json, &doc.current)
        ),
        format!(
            "{} {}",
            tr!("tui.options.labelDefault"),
            doc.default_text
                .clone()
                .unwrap_or_else(|| tr!("tui.options.noDefault"))
        ),
        format!(
            "{} {}",
            tr!("tui.options.labelKind"),
            doc.editor.kind_word()
        ),
        format!("{} {}", tr!("tui.options.labelType"), doc.nix_type),
        format!(
            "{} {}",
            tr!("tui.options.labelDescription"),
            doc.description
        ),
        format!(
            "{} {}",
            tr!("tui.options.labelSet"),
            match &doc.set {
                Some(lit) => format!("{} ({lit})", tr!("tui.options.yes")),
                None => tr!("tui.options.no"),
            }
        ),
    ];
    if doc.danger {
        lines.push(format!(
            "{} {}",
            tr!("tui.options.labelCareful"),
            tr!("tui.options.yes")
        ));
    }
    if let Some(owner) = &doc.fixed {
        lines.push(format!("{} {}", tr!("tui.options.labelFixed"), owner));
    }
    if doc.read_only {
        lines.push(format!(
            "{} {}",
            tr!("tui.options.labelReadOnly"),
            tr!("tui.options.yes")
        ));
    }
    // The exact usage hint.
    lines.push(format!(
        "{} losos options set {} <VALUE>",
        tr!("tui.options.usage"),
        doc.name
    ));
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings() -> Settings {
        Settings {
            sharing_my_storage: true,
            host_name: "mattbox".into(),
            gpu_enable: false,
            proxy_enable: false,
            cluster_enable: true,
            share_compute: true,
            compute_window_start: "23:00".into(),
            compute_window_end: "07:00".into(),
            hardening_apparmor: false,
            hardening_malloc: false,
            hardening_nosmt: false,
            hardening_usbguard: true,
        }
    }

    /// A small document in the shape `nix/options-doc.nix` + `join` produce.
    fn options() -> Value {
        json!({
            "available": true,
            "version": 1,
            "options": [
                {"name":"cloud.trashDays","group":"cloud","editor":{"kind":"int","min":1,"max":365},
                 "nixType":"integer","description":"days in trash","default":90,"defaultText":"90",
                 "current":90,"danger":false,"fixed":null,"readOnly":false,"set":null},
                {"name":"hostName","group":"general","editor":{"kind":"str"},"nixType":"string",
                 "description":"The box's name.","default":"mattbox","defaultText":"\"mattbox\"",
                 "current":"mattbox","danger":true,"fixed":null,"readOnly":false,"set":null},
                {"name":"gpu.enable","group":"gpu","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":false,"current":false,"danger":false,"fixed":null,"readOnly":false,"set":null},
                {"name":"cluster.computeWindow.start","group":"cluster","editor":{"kind":"str"},
                 "nixType":"string","default":"23:00","current":"23:00","danger":true,
                 "fixed":null,"readOnly":false,"set":null},
                {"name":"repos.site.defaultPrivate","group":"repos",
                 "editor":{"kind":"enum","values":["last","private","public"]},"nixType":"one of",
                 "default":"last","current":"last","danger":false,"fixed":null,"readOnly":false,"set":null},
                {"name":"cache.substituters","group":"cache","editor":{"kind":"list"},"nixType":"list",
                 "default":[],"current":[],"danger":false,"fixed":null,"readOnly":false,"set":null},
                {"name":"cluster.idleLoadThreshold","group":"cluster","editor":{"kind":"float"},
                 "nixType":"float","default":0.25,"current":0.25,"danger":true,"fixed":null,
                 "readOnly":false,"set":null},
                {"name":"tls.certFile","group":"tls","editor":{"kind":"nullable","inner":{"kind":"str"}},
                 "nixType":"null or string","default":null,"current":null,"danger":false,
                 "fixed":null,"readOnly":false,"set":null},
                {"name":"hiddenThing","group":"general","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":false,"current":false,"danger":false,"fixed":null,"readOnly":false,
                 "set":null,"hidden":true},
                {"name":"tpm.enable","group":"tpm","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":true,"current":true,"danger":false,"fixed":"installer","readOnly":true,"set":null},
                {"name":"readOnlyThing","group":"general","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":true,"current":true,"danger":false,"fixed":null,"readOnly":true,"set":null},
                {"name":"backend.package","group":"backend","editor":{"kind":"opaque","reason":"package"},
                 "nixType":"package","default":null,"current":null,"danger":true,"fixed":null,
                 "readOnly":true,"set":null},
                {"name":"secretThing","group":"general","editor":{"kind":"str"},"nixType":"string",
                 "default":"","current":"","danger":false,"fixed":null,"readOnly":false,"set":"\"x\"",
                 "hidden":true}
            ],
            "stray": []
        })
    }

    // ── literal conversion of every kind ──

    #[test]
    fn bool_accepts_true_false_on_off_yes_no() {
        for yes in ["true", "on", "yes", "TRUE", "On", "YES"] {
            assert_eq!(
                value_to_literal(&Editor::Bool, yes).unwrap(),
                "true",
                "{yes}"
            );
        }
        for no in ["false", "off", "no", "FALSE", "Off", "NO"] {
            assert_eq!(
                value_to_literal(&Editor::Bool, no).unwrap(),
                "false",
                "{no}"
            );
        }
        assert_eq!(
            value_to_literal(&Editor::Bool, "1").unwrap_err(),
            ValueError::Bool
        );
        assert_eq!(
            value_to_literal(&Editor::Bool, "").unwrap_err(),
            ValueError::Bool
        );
        assert_eq!(
            value_to_literal(&Editor::Bool, "y").unwrap_err(),
            ValueError::Bool
        );
    }

    #[test]
    fn int_must_be_an_integer_within_min_max() {
        let editor = Editor::Int {
            min: Some(1),
            max: Some(100),
        };
        assert_eq!(value_to_literal(&editor, "14").unwrap(), "14");
        assert_eq!(value_to_literal(&editor, " 14 ").unwrap(), "14");
        assert_eq!(
            value_to_literal(&editor, "-3").unwrap_err(),
            ValueError::IntBetween(1, 100)
        );
        assert_eq!(
            value_to_literal(&editor, "101").unwrap_err(),
            ValueError::IntBetween(1, 100)
        );
        assert_eq!(
            value_to_literal(&editor, "1.5").unwrap_err(),
            ValueError::Int
        );
        assert_eq!(value_to_literal(&editor, "x").unwrap_err(), ValueError::Int);
        assert_eq!(value_to_literal(&editor, "").unwrap_err(), ValueError::Int);
        assert_eq!(
            value_to_literal(
                &Editor::Int {
                    min: Some(50),
                    max: None
                },
                "10"
            )
            .unwrap_err(),
            ValueError::IntAtLeast(50)
        );
        assert_eq!(
            value_to_literal(
                &Editor::Int {
                    min: None,
                    max: Some(100)
                },
                "1000"
            )
            .unwrap_err(),
            ValueError::IntAtMost(100)
        );
        assert_eq!(
            value_to_literal(
                &Editor::Int {
                    min: None,
                    max: None
                },
                "-5"
            )
            .unwrap(),
            "-5"
        );
    }

    #[test]
    fn float_needs_a_decimal_point_and_accepts_1_writing_1_0() {
        assert_eq!(value_to_literal(&Editor::Float, "1").unwrap(), "1.0");
        assert_eq!(value_to_literal(&Editor::Float, "1.0").unwrap(), "1.0");
        assert_eq!(value_to_literal(&Editor::Float, "0.25").unwrap(), "0.25");
        assert_eq!(value_to_literal(&Editor::Float, "-2.5").unwrap(), "-2.5");
        assert_eq!(value_to_literal(&Editor::Float, "-1").unwrap(), "-1.0");
        assert_eq!(
            value_to_literal(&Editor::Float, "1.").unwrap_err(),
            ValueError::Float
        );
        assert_eq!(
            value_to_literal(&Editor::Float, ".5").unwrap_err(),
            ValueError::Float
        );
        assert_eq!(
            value_to_literal(&Editor::Float, "1e3").unwrap_err(),
            ValueError::Float
        );
        assert_eq!(
            value_to_literal(&Editor::Float, "nan").unwrap_err(),
            ValueError::Float
        );
        assert_eq!(
            value_to_literal(&Editor::Float, "inf").unwrap_err(),
            ValueError::Float
        );
        assert_eq!(
            value_to_literal(&Editor::Float, "x").unwrap_err(),
            ValueError::Float
        );
    }

    #[test]
    fn str_is_plain_text_quoted_with_nix_string() {
        let editor = Editor::Str {
            pattern: None,
            form: None,
        };
        assert_eq!(value_to_literal(&editor, "hello").unwrap(), "\"hello\"");
        assert_eq!(value_to_literal(&editor, "a\"b").unwrap(), "\"a\\\"b\"");
        assert_eq!(value_to_literal(&editor, "a\\b").unwrap(), "\"a\\\\b\"");
        assert_eq!(value_to_literal(&editor, "").unwrap(), "\"\"");
        assert_eq!(nix_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }

    #[test]
    fn enum_must_be_one_of_values() {
        let editor = Editor::Enum {
            values: vec!["last".into(), "private".into(), "public".into()],
        };
        assert_eq!(value_to_literal(&editor, "private").unwrap(), "\"private\"");
        assert_eq!(
            value_to_literal(&editor, "open").unwrap_err(),
            ValueError::NotOneOf(vec!["last".into(), "private".into(), "public".into()])
        );
    }

    #[test]
    fn list_is_comma_separated_items_quoted_and_empty_is_empty_list() {
        let editor = Editor::List;
        assert_eq!(value_to_literal(&editor, "a,b").unwrap(), "[ \"a\" \"b\" ]");
        assert_eq!(
            value_to_literal(&editor, "a, b").unwrap(),
            "[ \"a\" \"b\" ]"
        );
        assert_eq!(value_to_literal(&editor, "a b").unwrap(), "[ \"a b\" ]");
        assert_eq!(value_to_literal(&editor, "").unwrap(), "[ ]");
        assert_eq!(value_to_literal(&editor, "   ").unwrap(), "[ ]");
        assert_eq!(list_literal(&[]), "[ ]");
        assert_eq!(
            list_literal(&["a".into(), "b c".into()]),
            "[ \"a\" \"b c\" ]"
        );
        assert_eq!(
            value_to_literal(&editor, "a\"b,c").unwrap(),
            "[ \"a\\\"b\" \"c\" ]"
        );
    }

    #[test]
    fn nullable_accepts_null_or_the_inner_kind() {
        let editor = Editor::Nullable {
            inner: Box::new(Editor::Str {
                pattern: None,
                form: None,
            }),
        };
        assert_eq!(value_to_literal(&editor, "null").unwrap(), "null");
        assert_eq!(value_to_literal(&editor, "hello").unwrap(), "\"hello\"");
        let editor = Editor::Nullable {
            inner: Box::new(Editor::Int {
                min: None,
                max: None,
            }),
        };
        assert_eq!(value_to_literal(&editor, "null").unwrap(), "null");
        assert_eq!(value_to_literal(&editor, "3").unwrap(), "3");
        assert_eq!(value_to_literal(&editor, "x").unwrap_err(), ValueError::Int);
    }

    #[test]
    fn opaque_is_refused_with_its_reason() {
        let editor = Editor::Opaque {
            reason: "package".into(),
        };
        assert_eq!(
            value_to_literal(&editor, "anything").unwrap_err(),
            ValueError::Opaque("package".into())
        );
    }

    #[test]
    fn a_line_break_in_a_value_is_refused() {
        let str_kind = Editor::Str {
            pattern: None,
            form: None,
        };
        assert_eq!(
            value_to_literal(&str_kind, "a\nlosos.admin.x = true;").unwrap_err(),
            ValueError::Control
        );
        assert_eq!(
            value_to_literal(&Editor::List, "a,b\r").unwrap_err(),
            ValueError::Control
        );
    }

    #[test]
    fn dollar_brace_is_always_refused() {
        let kinds = [
            Editor::Bool,
            Editor::Str {
                pattern: None,
                form: None,
            },
            Editor::Int {
                min: None,
                max: None,
            },
            Editor::Float,
            Editor::Enum {
                values: vec!["a".into()],
            },
            Editor::List,
            Editor::Nullable {
                inner: Box::new(Editor::Str {
                    pattern: None,
                    form: None,
                }),
            },
        ];
        for kind in kinds {
            assert_eq!(
                value_to_literal(&kind, "x${builtins.readFile \"/etc/passwd\"}").unwrap_err(),
                ValueError::Interpolation,
                "{kind:?}"
            );
        }
        // Even inside a list item.
        assert_eq!(
            value_to_literal(&Editor::List, "a,${x}").unwrap_err(),
            ValueError::Interpolation
        );
        // Even on a nullable inner value.
        assert_eq!(
            value_to_literal(
                &Editor::Nullable {
                    inner: Box::new(Editor::Str {
                        pattern: None,
                        form: None
                    })
                },
                "${x}"
            )
            .unwrap_err(),
            ValueError::Interpolation
        );
    }

    // ── owned-name handling ──

    #[test]
    fn owned_names_live_in_settings_not_extras() {
        let opts = options();
        let s = settings();
        assert!(OWNED_NAMES.iter().all(|n| is_owned(n)));
        // A bool owned name changes its Settings field, no extra line.
        let plan = plan_set(&opts, &s, "gpu.enable", "on").unwrap();
        assert!(plan.new_body.contains("losos.gpu.enable = true;"));
        assert!(!plan.new_body.contains("losos.gpu.enable = on;"));
        // `losos.` prefix is optional.
        let plan = plan_set(&opts, &s, "losos.gpu.enable", "off").unwrap();
        assert!(plan.new_body.contains("losos.gpu.enable = false;"));
        // hostName with is_valid_host_name.
        let plan = plan_set(&opts, &s, "hostName", "mattbox-2").unwrap();
        assert!(plan.new_body.contains("losos.hostName = \"mattbox-2\";"));
        assert!(!plan.new_body.contains("losos.hostName = \"mattbox\";"));
        // and validators refuse.
        assert!(matches!(
            plan_set(&opts, &s, "hostName", "-bad").unwrap_err(),
            Refusal::Value {
                error: ValueError::HostName,
                ..
            }
        ));
        assert!(matches!(
            plan_set(&opts, &s, "hostName", "a b").unwrap_err(),
            Refusal::Value {
                error: ValueError::HostName,
                ..
            }
        ));
        // compute window times with is_valid_time.
        let plan = plan_set(&opts, &s, "cluster.computeWindow.start", "05:30").unwrap();
        assert!(plan
            .new_body
            .contains("losos.cluster.computeWindow.start = \"05:30\";"));
        assert!(matches!(
            plan_set(&opts, &s, "cluster.computeWindow.start", "25:00").unwrap_err(),
            Refusal::Value {
                error: ValueError::Time,
                ..
            }
        ));
        assert!(matches!(
            plan_set(&opts, &s, "cluster.computeWindow.end", "7:00").unwrap_err(),
            Refusal::Value {
                error: ValueError::Time,
                ..
            }
        ));
        // owned names are still always written (the 12 lines stay).
        let n = plan.new_body.matches("losos.").count();
        assert!(n >= 12);
    }

    #[test]
    fn unset_on_an_owned_name_is_refused() {
        let opts = options();
        let s = settings();
        for name in OWNED_NAMES {
            assert!(
                matches!(
                    plan_unset(&opts, &s, name).unwrap_err(),
                    Refusal::UnsetOwned { .. }
                ),
                "{name}"
            );
        }
    }

    // ── set / unset ──

    #[test]
    fn set_adds_or_replaces_a_non_owned_line_and_unset_removes_it() {
        let opts = options();
        let s = settings();
        let plan = plan_set(&opts, &s, "cloud.trashDays", "14").unwrap();
        assert!(plan.new_body.contains("losos.cloud.trashDays = 14;"));
        assert!(!plan.unchanged());
        // owned lines kept.
        assert!(plan.new_body.contains("losos.hostName = \"mattbox\";"));
        // unset removes the line; use default, never write the default.
        let mut opts2 = opts.clone();
        opts2["options"][0]["set"] = json!("14");
        let plan = plan_unset(&opts2, &s, "cloud.trashDays").unwrap();
        assert!(!plan.new_body.contains("losos.cloud.trashDays"));
        assert!(plan.new_body.contains("losos.hostName = \"mattbox\";"));
    }

    #[test]
    fn hidden_is_fine_to_set_but_not_listed() {
        let opts = options();
        let s = settings();
        // not in the list...
        let lines = list_lines(&opts, None);
        assert!(!lines.iter().any(|l| l.contains("hiddenThing")));
        assert!(!lines.iter().any(|l| l.contains("secretThing")));
        // ...but can be set.
        let plan = plan_set(&opts, &s, "hiddenThing", "true").unwrap();
        assert!(plan.new_body.contains("losos.hiddenThing = true;"));
        // a hidden option that is set still isn't listed.
        let plan = plan_set(&opts, &s, "secretThing", "y").unwrap();
        assert!(plan.new_body.contains("losos.secretThing = \"y\";"));
        assert!(!list_lines(&opts, None)
            .iter()
            .any(|l| l.contains("secretThing")));
    }

    #[test]
    fn unknown_option_name_is_refused() {
        let opts = options();
        let s = settings();
        assert!(matches!(
            plan_set(&opts, &s, "nope", "1").unwrap_err(),
            Refusal::UnknownOption { .. }
        ));
        assert!(matches!(
            plan_set(&opts, &s, "losos.nope", "1").unwrap_err(),
            Refusal::UnknownOption { .. }
        ));
        assert!(matches!(
            plan_unset(&opts, &s, "nope").unwrap_err(),
            Refusal::UnknownOption { .. }
        ));
        assert!(matches!(
            get_lines(&opts, "nope").unwrap_err(),
            Refusal::UnknownOption { .. }
        ));
    }

    #[test]
    fn read_only_or_fixed_is_refused_with_who_owns_it() {
        let opts = options();
        let s = settings();
        match plan_set(&opts, &s, "tpm.enable", "false").unwrap_err() {
            Refusal::Fixed { owner, .. } => assert_eq!(owner, "installer"),
            other => panic!("expected Fixed, got {other:?}"),
        }
        assert!(matches!(
            plan_unset(&opts, &s, "tpm.enable").unwrap_err(),
            Refusal::Fixed { .. } | Refusal::UnsetOwned { .. } | Refusal::ReadOnly { .. }
        ));
        assert!(matches!(
            plan_set(&opts, &s, "readOnlyThing", "false").unwrap_err(),
            Refusal::ReadOnly { .. }
        ));
        // opaque is refused with its reason.
        match plan_set(&opts, &s, "backend.package", "x").unwrap_err() {
            Refusal::Opaque { reason, .. } => assert_eq!(reason, "package"),
            other => panic!("expected Opaque, got {other:?}"),
        }
    }

    #[test]
    fn unavailable_options_are_refused() {
        let opts = json!({ "available": false, "options": [], "stray": [] });
        let s = settings();
        assert!(matches!(
            plan_set(&opts, &s, "cloud.trashDays", "14").unwrap_err(),
            Refusal::Unavailable
        ));
        assert!(matches!(
            plan_unset(&opts, &s, "cloud.trashDays").unwrap_err(),
            Refusal::Unavailable
        ));
        assert!(matches!(
            get_lines(&opts, "cloud.trashDays").unwrap_err(),
            Refusal::Unavailable
        ));
    }

    // ── stray lines ──

    #[test]
    fn stray_lines_block_set_and_unset_until_removed() {
        let mut opts = options();
        opts["stray"] = json!([{ "key": "ghost", "value": "1" }]);
        let s = settings();
        // set is refused, told to remove first.
        match plan_set(&opts, &s, "cloud.trashDays", "14").unwrap_err() {
            Refusal::StrayPresent { key } => assert_eq!(key, "ghost"),
            other => panic!("expected StrayPresent, got {other:?}"),
        }
        // unset of another key is refused...
        assert!(matches!(
            plan_unset(&opts, &s, "cloud.trashDays").unwrap_err(),
            Refusal::StrayPresent { .. }
        ));
        // ...but unset of the stray key IS allowed and removes it.
        let plan = plan_unset(&opts, &s, "ghost").unwrap();
        assert!(!plan.new_body.contains("losos.ghost"));
        assert!(plan.new_body.contains("losos.hostName = \"mattbox\";"));
        // list still prints the stray line.
        assert!(list_lines(&opts, None)
            .iter()
            .any(|l| l.contains("losos.ghost = 1")));
    }

    // ── unchanged-body detection ──

    #[test]
    fn unchanged_body_is_detected() {
        let opts = options();
        let s = settings();
        // set to the value already in effect / written → nothing changed.
        let plan = plan_set(&opts, &s, "gpu.enable", "false").unwrap();
        assert!(plan.unchanged(), "{}", plan.new_body);
        let plan = plan_set(&opts, &s, "cloud.trashDays", "90").unwrap();
        // not currently set in overrides.nix; adding an explicit line changes the body.
        assert!(!plan.unchanged());
        // owned already at that value.
        let plan = plan_set(&opts, &s, "hostName", "mattbox").unwrap();
        assert!(plan.unchanged());
        // unset of an unset option.
        let plan = plan_unset(&opts, &s, "cloud.trashDays").unwrap();
        assert!(plan.unchanged());
        // body_unchanged is plain equality.
        assert!(body_unchanged("a", "a"));
        assert!(!body_unchanged("a", "b"));
    }

    // ── list / get ──

    #[test]
    fn list_prints_one_line_per_non_hidden_option_with_markers_then_strays() {
        let mut opts = options();
        opts["options"][0]["set"] = json!("14");
        opts["options"][0]["current"] = json!(14);
        opts["stray"] = json!([{ "key": "ghost", "value": "1" }]);
        let lines = list_lines(&opts, None);
        let line = lines
            .iter()
            .find(|l| l.starts_with("losos.cloud.trashDays"))
            .unwrap();
        assert!(line.contains("= 14"), "{line}");
        assert!(line.contains("set"), "{line}");
        // careful (danger) marker.
        assert!(lines
            .iter()
            .any(|l| l.starts_with("losos.hostName") && l.contains("careful")));
        // fixed marker.
        assert!(lines
            .iter()
            .any(|l| l.starts_with("losos.tpm.enable") && l.contains("fixed")));
        // stray last.
        assert!(
            lines.last().unwrap().contains("losos.ghost = 1"),
            "{:?}",
            lines.last()
        );
        // filtered by substring.
        let lines = list_lines(&opts, Some("trash"));
        assert!(lines.iter().any(|l| l.starts_with("losos.cloud.trashDays")));
        assert!(!lines.iter().any(|l| l.starts_with("losos.hostName")));
    }

    #[test]
    fn get_shows_value_default_kind_description_set_and_usage() {
        let opts = options();
        let lines = get_lines(&opts, "cloud.trashDays").unwrap();
        let text = lines.join("\n");
        assert!(text.contains("losos.cloud.trashDays"));
        assert!(text.contains("90"), "{text}");
        assert!(text.contains("days in trash"), "{text}");
        assert!(text.contains("int (min 1, max 365)"), "{text}");
        assert!(text.contains("losos options set cloud.trashDays"), "{text}");
        // enum choices.
        let lines = get_lines(&opts, "repos.site.defaultPrivate").unwrap();
        assert!(lines.join("\n").contains("last, private, public"));
        // `losos.` prefix optional.
        assert!(get_lines(&opts, "losos.cloud.trashDays").is_ok());
    }

    #[test]
    fn name_normalisation_strips_the_losos_prefix() {
        assert_eq!(normalize_name("losos.cloud.trashDays"), "cloud.trashDays");
        assert_eq!(normalize_name("cloud.trashDays"), "cloud.trashDays");
    }
}
