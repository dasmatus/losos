//! What the page found when it tried an app.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use super::{Limit, Refused};

/// What the page's try of an app found
/// (`admin-ui/app/src/app-frame/runtime.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Default, losos_fields::Fields)]
#[fields(get(shown, pressed, errors), with)]
pub struct TryReport {
    /// What it showed, a line per element.
    shown: Vec<String>,
    /// The first button's words.
    pressed: String,
    /// The collections that changed when it was pressed.
    kept: Vec<String>,
    /// When none did, the choices changed before pressing again.
    chose: Vec<String>,
    /// The collections that changed then.
    kept_after_choosing: Vec<String>,
    /// What it threw on start.
    errors: Vec<String>,
    threw_on_press: Vec<String>,
}

impl TryReport {
    /// Read the page's document into the trial's id and its report, every
    /// list cut to [`Limit::ReportLines`] of [`Limit::ReportChars`].
    ///
    /// # Errors
    /// A sentence for a 400.
    pub fn parse(doc: &Value) -> Result<(String, TryReport), Refused> {
        let Some(trial) = doc.get("trial").and_then(Value::as_str) else {
            return Err(Refused::new(400, "the report names no trial"));
        };
        let lines = |key: &str| Self::lines(doc, key);
        Ok((
            trial.to_string(),
            TryReport {
                shown: lines("shown"),
                pressed: Self::line(doc.get("pressed").and_then(Value::as_str).unwrap_or("")),
                kept: lines("kept"),
                chose: lines("chose"),
                kept_after_choosing: lines("keptAfterChoosing"),
                errors: lines("errors"),
                threw_on_press: lines("threwOnPress"),
            },
        ))
    }

    fn line(text: &str) -> String {
        text.chars()
            .filter(|letter| !letter.is_control())
            .take(Limit::ReportChars.value())
            .collect()
    }

    fn lines(doc: &Value, key: &str) -> Vec<String> {
        doc.get(key)
            .and_then(Value::as_array)
            .map_or_default(|all| {
                all.iter()
                    .filter_map(Value::as_str)
                    .take(Limit::ReportLines.value())
                    .map(Self::line)
                    .collect()
            })
    }

    /// What a try found wrong, as sentences for the model and the owner: the
    /// app stops on start, or on the press, keeps an entry only once a
    /// choice is changed from the one it shows first, or kept nothing when
    /// its fields were filled in and the first button pressed.
    #[must_use]
    pub fn problems(&self) -> Vec<String> {
        if !self.errors.is_empty() {
            return self
                .errors
                .iter()
                .map(|error| format!("When the app starts, it stops with: {error}"))
                .collect();
        }
        let pressed = &self.pressed;
        if !self.threw_on_press.is_empty() {
            return self
                .threw_on_press
                .iter()
                .map(|error| format!("Pressing \"{pressed}\" stops the app with: {error}"))
                .collect();
        }
        let mut found = Vec::new();
        if !self.kept.is_empty() {
            return found;
        }
        if !self.kept_after_choosing.is_empty() {
            let choices = self
                .chose
                .iter()
                .map(|choice| format!("\"{choice}\""))
                .collect::<Vec<_>>()
                .join(" and ");
            found.push(format!(
                "With {choices} left at its first choice, pressing \"{pressed}\" keeps nothing; it adds only once another choice is picked. The state behind {choices} starts empty while the list shows its first choice: start it at the first choice instead."
            ));
        } else if self.has_fields() && !pressed.is_empty() {
            found.push(format!(
                "When every field was filled in and \"{pressed}\" was pressed, the app kept nothing. The button that adds an entry must call add on a useCollection with what was typed."
            ));
        }
        found
    }

    /// Whether the app shows a field to type in; a checkbox is not one.
    fn has_fields(&self) -> bool {
        self.shown.iter().any(|line| {
            (line.starts_with("input[")
                && !line.starts_with("input[checkbox]")
                && !line.starts_with("input[radio]"))
                || line.starts_with("textarea")
        })
    }
}
