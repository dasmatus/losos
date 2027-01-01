//! The options that do not build without another (`requires` in
//! `nix/options-needs.nix`): an Apply that breaks one is refused, before a
//! rebuild fails on it.

use super::{Alias, Editor, Literal, OptionDoc, OptionsDoc};
use alloc::format;
use alloc::string::String;
use serde_json::Value;

/// The `losos.<key> = <literal>;` lines of an `overrides.nix`.
type Lines = [(String, String)];

impl OptionsDoc {
    /// Why the settings in `lines` would not build together, as the sentence
    /// for the owner.
    pub(super) fn check_requires(&self, lines: &Lines) -> Result<(), String> {
        let broken = self.options.iter().find_map(|option| {
            let other = self.find(option.requires.as_deref()?)?;
            (option.surely_used(lines) && other.surely_missing(lines)).then_some((option, other))
        });
        let Some((option, other)) = broken else {
            return Ok(());
        };
        let (state, cure) = if other.editor == Editor::Bool {
            ("off", "turn that on")
        } else {
            ("empty", "fill that in")
        };
        let undo = if option.editor == Editor::Bool {
            "turn this off"
        } else {
            "empty this"
        };
        Err(format!(
            "losos.{} needs losos.{}, which is {state}: {cure}, or {undo}",
            option.name, other.name
        ))
    }
}

impl OptionDoc {
    /// Whether the option is on or filled in once `lines` are all there is.
    /// Without a line of its own, only when its default and the running
    /// value agree: a line this Apply removes may have set the latter.
    fn surely_used(&self, lines: &Lines) -> bool {
        self.line(lines).map_or_else(
            || Self::holds(&self.default) && Self::holds(&self.current),
            |raw| Literal::new(raw).holds(),
        )
    }

    /// Whether it is off or empty. A switch without a line counts as on: a
    /// module may turn it on together with the option that needs it.
    fn surely_missing(&self, lines: &Lines) -> bool {
        self.line(lines).map_or_else(
            || {
                self.editor != Editor::Bool
                    && !Self::holds(&self.default)
                    && !Self::holds(&self.current)
            },
            |raw| !Literal::new(raw).holds(),
        )
    }

    fn line<'a>(&self, lines: &'a Lines) -> Option<&'a str> {
        lines
            .iter()
            .find(|(key, _)| Alias::canonical(key) == self.name)
            .map(|(_, raw)| raw.as_str())
    }

    fn holds(value: &Value) -> bool {
        match value {
            Value::Null | Value::Bool(false) => false,
            Value::String(text) => !text.is_empty(),
            Value::Array(items) => !items.is_empty(),
            _ => true,
        }
    }
}
