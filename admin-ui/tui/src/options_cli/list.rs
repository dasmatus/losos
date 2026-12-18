//! `losos options list` and `losos options get`: the option document as
//! lines for a terminal.

use serde_json::Value;

use super::{available, normalize_name, stray_of, OptionDoc, Refusal};
use crate::tr;
use crate::tui::panes::OptionText;

/// The option document as lines for a terminal.
pub struct OptionLines;

impl OptionLines {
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
                if !OptionLines::matches_filter(&doc.name, filter) {
                    continue;
                }
                let editor_json = v.get("editor").cloned().unwrap_or(Value::Null);
                let value = OptionText::describe_value(&editor_json, &doc.current);
                out.push(format!(
                    "losos.{} = {}{}",
                    doc.name,
                    value,
                    OptionLines::marker(doc.set.is_some(), doc.danger, doc.fixed.is_some())
                ));
            }
        }
        out.extend(OptionLines::stray_lines(options));
        out
    }

    /// The stray lines, `losos.<key> = <literal>`.
    #[must_use]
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
    /// # Errors
    /// When the option does not exist.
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
                OptionText::describe_value(&editor_json, &doc.current)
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
}
