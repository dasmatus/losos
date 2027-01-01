//! The gate every assignment of an Apply passes.

use super::{Alias, Editor, OptionsDoc};
use crate::overrides::{Overrides, Retired};
use alloc::format;
use alloc::string::String;

/// An Apply the gate turned down, with the sentence for the owner.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), get, take, new)]
#[error("{0}")]
pub struct Rejected(String);

impl OptionsDoc {
    /// Check an Apply, which `nixos-rebuild` evaluates as root.
    ///
    /// # Errors
    /// When an assignment is refused, naming its key, or one option is on
    /// without another it does not build without.
    pub fn check_body(&self, body: &str) -> Result<(), Rejected> {
        let lines = Overrides::new(body).assignments();
        lines
            .iter()
            // An older box's line for something it no longer has: the write
            // drops it.
            .filter(|(key, _)| !Retired::holds(key))
            .try_for_each(|(key, raw)| {
                self.check_assignment(key, raw)
                    .map_err(|why| Rejected(format!("losos.{key} {why}")))
            })?;
        self.check_requires(&lines).map_err(Rejected)
    }

    /// Why `key` may not be set to `raw`, to be read after the key.
    fn check_assignment(&self, key: &str, raw: &str) -> Result<(), String> {
        let Some(option) = self.find(Alias::canonical(key)) else {
            return Err("is not an option this box declares".into());
        };
        if let Some(owner) = &option.fixed {
            return Err(format!(
                "is set by the {owner} and cannot be changed from here"
            ));
        }
        if let Editor::Opaque { reason } = &option.editor {
            return Err(format!(
                "is a {reason}; it is chosen by the flake, not by a setting"
            ));
        }
        if raw.contains("${") {
            return Err("must not contain Nix interpolation".into());
        }
        option.editor.fits(raw)
    }
}
