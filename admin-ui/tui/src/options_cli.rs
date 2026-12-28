//! `losos options`, headless: read and change any `losos.*` option through
//! lososd, without editing Nix files. The box says everything needed at
//! `optionsList` (every declared `losos.*`, its editor kind, current
//! value, `set` literal, `danger`, `fixed`, `readOnly`, `hidden`) and
//! `settings` (the eleven settings the box always writes); a change
//! is a `settingsApply` with the WHOLE new `modules/overrides.nix`, built
//! by `tui::form::build_overrides_nix`. The client check here is a
//! courtesy: lososd validates every line itself (`backend/state-core/src/options.rs`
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
    is_valid_host_name, is_valid_time, nix_string, OverridesFile, SettingKey, SettingValue,
    Settings, OWNED_NAMES,
};

mod list;
pub use list::OptionLines;

/// `losos.` is optional on NAME; strip it.
#[must_use]
pub fn normalize_name(name: &str) -> &str {
    name.strip_prefix("losos.").unwrap_or(name)
}

// ── The editor kind ──────────────────────────────────────────────────────

/// One option's editor, as `optionsList` describes it (`editor.kind`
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
            v.and_then(Value::as_array).map_or_default(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_string))
                    .collect()
            })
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
            Some("nullable") => Editor::Nullable {
                inner: Box::new(v.get("inner").map_or(
                    Editor::Opaque {
                        reason: "unknown".into(),
                    },
                    Editor::from_json,
                )),
            },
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
    #[must_use]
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
    #[must_use]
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
#[must_use]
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
/// # Errors
/// When `value` is not a decimal number with a point.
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
#[must_use]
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
#[must_use]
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
/// # Errors
/// When `value` does not fit the editor's kind.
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

/// One declared option, from `optionsList`.
#[derive(Debug, Clone)]
pub struct OptionDoc {
    name: String,
    editor: Editor,
    description: String,
    default_text: Option<String>,
    current: Value,
    danger: bool,
    fixed: Option<String>,
    read_only: bool,
    hidden: bool,
    set: Option<String>,
    nix_type: String,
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

/// The box says it has the document.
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

// ── The eleven owned names ───────────────────────────────────────────────

/// A `losos.*` name the settings always write; it lives in `Settings`, not
/// in extras.
#[must_use]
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
    #[must_use]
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
#[must_use]
pub fn current_body(settings: &Settings, options: &Value) -> String {
    OverridesFile::build_overrides_nix(settings, &OverridesFile::extras_of(options))
}

/// Nothing changed: the new body equals the current one.
#[must_use]
pub fn body_unchanged(new_body: &str, current: &str) -> bool {
    new_body == current
}

/// A `set`/`unset` ready to POST: the whole new body, plus what the
/// command needs to say.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, new_body, danger))]
pub struct Change {
    name: String,
    current_body: String,
    new_body: String,
    /// `danger` on the option: ask before rebuilding.
    danger: bool,
}

impl Change {
    #[must_use]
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
/// # Errors
/// Why the option cannot be set to that value.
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
    let extras = OverridesFile::extras_of(options);

    if let Some((key, kind)) = owned {
        // An owned name changes the Settings field, never an extra line.
        let mut s = settings.clone();
        match kind {
            OwnedKind::Bool => {
                let editor = doc.as_ref().map_or(&Editor::Bool, |d| &d.editor);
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
        let new_body = OverridesFile::build_overrides_nix(&s, &extras);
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
    let new_body = OverridesFile::build_overrides_nix(settings, &extras);
    Ok(Change {
        name: name.to_string(),
        current_body: current,
        new_body,
        danger: doc.danger,
    })
}

/// `losos options unset NAME`, everything decided before any POST. Unset
/// means use the default: remove the line, never write the default value.
/// # Errors
/// Why the option cannot be unset.
pub fn plan_unset(options: &Value, settings: &Settings, name: &str) -> Result<Change, Refusal> {
    let name = normalize_name(name);
    if !available(options) {
        return Err(Refusal::Unavailable);
    }
    // The eleven the settings page always writes cannot be unset.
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
    let mut extras = OverridesFile::extras_of(options);
    extras.retain(|(n, _)| n != name);
    let new_body = OverridesFile::build_overrides_nix(settings, &extras);
    Ok(Change {
        name: name.to_string(),
        current_body: current,
        new_body,
        danger: doc.as_ref().is_some_and(|d| d.danger),
    })
}

#[cfg(test)]
mod tests;
