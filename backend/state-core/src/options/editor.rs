//! The editor an option gets, and the literals that fit it.

use super::Literal;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The editor a declaration gets, by its Nix type (`classify` in
/// `nix/options-doc.nix`). The JSON carries `kind` plus the fields below.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Editor {
    /// `true` or `false`.
    Bool,
    /// A string.
    Str {
        /// What it must match, as the pane checks it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pattern: Option<String>,
        /// `"path"` for the secret-path options: a file on the box, typed as
        /// a string.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        form: Option<String>,
    },
    /// A whole number between two bounds, either of which may be missing.
    Int {
        /// The smallest value taken.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<i64>,
        /// The largest value taken.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<i64>,
    },
    /// A decimal number.
    Float,
    /// One of a few strings.
    Enum {
        /// The strings it may be.
        values: Vec<String>,
    },
    /// A list of strings, one Nix list literal on one line.
    List,
    /// `null`, or what the inner editor takes.
    Nullable {
        /// The editor of a value that is not `null`.
        inner: Box<Editor>,
    },
    /// Shown, never edited: a package, a path, an attribute set.
    Opaque {
        /// What it is, for the sentence that refuses an edit.
        reason: String,
    },
}

impl Editor {
    /// Whether `raw`, one Nix literal, is a value of this kind.
    ///
    /// # Errors
    /// Why not, to be read after `losos.<key> `, so it starts with a verb.
    pub fn fits(&self, raw: &str) -> Result<(), String> {
        match self {
            Editor::Bool if matches!(raw, "true" | "false") => Ok(()),
            Editor::Bool => Err("must be true or false".to_string()),
            Editor::Int { min, max } => Self::fits_bounds(raw, *min, *max),
            Editor::Float if Self::is_decimal(raw) => Ok(()),
            Editor::Float => Err("must be a decimal number such as 0.25".to_string()),
            Editor::Str { .. } => Self::unquoted(raw).map(|_| ()),
            Editor::Enum { values } => {
                if values.contains(&Self::unquoted(raw)?) {
                    Ok(())
                } else {
                    Err(format!("must be one of {}", values.join(", ")))
                }
            }
            Editor::List => Literal::new(raw).string_list().map(|_| ()).ok_or_else(|| {
                "must be a list of double-quoted strings, such as [ \"a\" \"b\" ]".to_string()
            }),
            Editor::Nullable { .. } if raw == "null" => Ok(()),
            Editor::Nullable { inner } => inner.fits(raw).map_err(|why| format!("{why}, or null")),
            Editor::Opaque { reason } => Err(format!("is a {reason} and has no editor")),
        }
    }

    fn unquoted(raw: &str) -> Result<String, String> {
        Literal::new(raw)
            .string()
            .ok_or_else(|| "must be a double-quoted string".to_string())
    }

    fn fits_bounds(raw: &str, min: Option<i64>, max: Option<i64>) -> Result<(), String> {
        let value: i64 = raw
            .parse()
            .map_err(|_| "must be a whole number".to_string())?;
        if min.is_none_or(|least| value >= least) && max.is_none_or(|most| value <= most) {
            return Ok(());
        }
        Err(match (min, max) {
            (Some(least), Some(most)) => format!("must be between {least} and {most}"),
            (Some(least), None) => format!("must be at least {least}"),
            (None, Some(most)) => format!("must be at most {most}"),
            (None, None) => unreachable!("a bound was violated"),
        })
    }

    /// Nix's `isFloat` is false for `1`, so the literal must carry a point:
    /// `1.0`, `0.25`, `-2.5`.
    fn is_decimal(raw: &str) -> bool {
        let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        raw.strip_prefix('-')
            .unwrap_or(raw)
            .split_once('.')
            .is_some_and(|(whole, rest)| digits(whole) && digits(rest))
    }

    /// `value` as the Nix literal this editor takes, or `None` for a value
    /// of another kind: the inverse of [`Editor::fits`], and what the admin
    /// UI's `lib/option-value.ts` does for the browser.
    #[must_use]
    pub fn to_literal(&self, value: &Value) -> Option<String> {
        match (self, value) {
            (Editor::Bool, Value::Bool(on)) => Some(on.to_string()),
            (Editor::Int { .. }, Value::Number(number)) => {
                number.as_i64().map(|whole| whole.to_string())
            }
            (Editor::Float, Value::Number(number)) => number.as_f64().map(|float| {
                if float % 1.0 == 0.0 {
                    format!("{float:.1}")
                } else {
                    float.to_string()
                }
            }),
            (Editor::Str { .. } | Editor::Enum { .. }, Value::String(text)) => {
                Some(Literal::quote(text))
            }
            (Editor::List, Value::Array(items)) if items.is_empty() => Some("[ ]".to_string()),
            (Editor::List, Value::Array(items)) => items
                .iter()
                .map(|item| item.as_str().map(Literal::quote))
                .collect::<Option<Vec<String>>>()
                .map(|parts| format!("[ {} ]", parts.join(" "))),
            (Editor::Nullable { .. }, Value::Null) => Some("null".to_string()),
            (Editor::Nullable { inner }, value) => inner.to_literal(value),
            _ => None,
        }
    }
}
