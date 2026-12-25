//! The Advanced pane: every option, read only.

use super::super::model::{PaneModel, Row, Section, Tone};
use super::{form_loading, join_nonempty, Ctx};
use crate::i18n::t;
use crate::tr;
use serde_json::Value;

/// An option of the Advanced pane in words: its value and its row.
pub struct OptionText;

impl OptionText {
    /// The value as the pane shows it.
    pub fn describe_value(editor: &Value, value: &Value) -> String {
        match value {
            Value::Null => t("advanced.none"),
            Value::Bool(b) => t(if *b { "advanced.on" } else { "advanced.off" }),
            Value::Number(n) => {
                if editor["kind"] == "float" && n.is_i64() {
                    format!("{n}.0")
                } else {
                    n.to_string()
                }
            }
            Value::String(s) if s.is_empty() => "\"\"".to_string(),
            Value::String(s) => s.clone(),
            Value::Array(items) if items.is_empty() => t("advanced.none"),
            Value::Array(items) => items
                .iter()
                .map(|v| OptionText::describe_value(editor, v))
                .collect::<Vec<_>>()
                .join(", "),
            Value::Object(o) => o
                .get("package")
                .or_else(|| o.get("nix"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        }
    }

    /// One option as a row: its name and badges, description and default.
    fn option_row(option: &Value) -> Row {
        let name = option["name"].as_str().unwrap_or("-");
        let mut badges = Vec::new();
        if option["danger"] == Value::Bool(true) {
            badges.push(t("advanced.badge.danger"));
        }
        match option["fixed"].as_str() {
            Some("installer") => badges.push(t("advanced.badge.installer")),
            Some(owner) => badges.push(tr!("advanced.badge.fixed", owner = owner)),
            None => {}
        }
        if !option["set"].is_null() {
            badges.push(t("advanced.badge.set"));
        }
        let title = if badges.is_empty() {
            format!("losos.{name}")
        } else {
            format!("losos.{name}  [{}]", badges.join(", "))
        };
        let default = match option["defaultText"].as_str() {
            Some(text) => tr!("advanced.row.default", text = text),
            None => t("advanced.row.noDefault"),
        };
        Row::new(format!("option-{name}"), title)
            .detail(join_nonempty(
                &[
                    option["description"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    default,
                ],
                "\n",
            ))
            .value(OptionText::describe_value(
                &option["editor"],
                &option["current"],
            ))
            .tone(Tone::Ink)
    }
}

impl Ctx<'_> {
    pub(super) fn advanced(&self) -> PaneModel {
        let base = PaneModel::new(
            t("settings.panes.advanced.label"),
            t("tui.advanced.summary"),
        );
        if let Some(waiting) = form_loading(self.form) {
            return base.with(waiting);
        }
        let options = self
            .form
            .options()
            .as_ref()
            .filter(|o| o["available"] == Value::Bool(true));
        let Some(options) = options else {
            return base.with(vec![Section::new("none").notice(
                Tone::Muted,
                None,
                t("advanced.unavailable"),
            )]);
        };
        let mut groups: Vec<(String, Vec<&Value>)> = Vec::new();
        for option in options["options"].as_array().into_iter().flatten() {
            if option["hidden"] == Value::Bool(true) {
                continue;
            }
            let group = option["group"].as_str().unwrap_or("general").to_string();
            match groups.iter_mut().find(|(g, _)| *g == group) {
                Some((_, list)) => list.push(option),
                None => groups.push((group, vec![option])),
            }
        }
        groups.sort_by(|(a, _), (b, _)| match (a.as_str(), b.as_str()) {
            ("general", "general") => std::cmp::Ordering::Equal,
            ("general", _) => std::cmp::Ordering::Less,
            (_, "general") => std::cmp::Ordering::Greater,
            _ => a.cmp(b),
        });
        let mut sections: Vec<Section> = groups
            .into_iter()
            .map(|(group, list)| {
                let rows = list.into_iter().map(OptionText::option_row).collect();
                Section::new(format!("group-{group}"))
                    .title(if group == "general" {
                        t("advanced.group.general")
                    } else {
                        format!("losos.{group}")
                    })
                    .rows(rows)
            })
            .collect();
        let stray: Vec<Row> = options["stray"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| {
                let key = s["key"].as_str().unwrap_or("-");
                Row::new(format!("stray-{key}"), format!("losos.{key}"))
                    .value(s["value"].as_str().unwrap_or_default())
                    .tone(Tone::Crit)
            })
            .collect();
        if !stray.is_empty() {
            sections.push(
                Section::new("stray")
                    .title(t("advanced.stray.title"))
                    .rows(stray)
                    .caption(t("advanced.stray.caption")),
            );
        }
        sections.push(Section::new("caption").caption(t("advanced.caption")));
        base.with(sections)
    }
}
