//! The rules of one box as they are kept, and what they make of a password.

use alloc::{
    format,
    string::{String, ToString},
};

use losos_people_core::password::Secret;
use serde::{Deserialize, Serialize};

use crate::flaw::Flaw;
use crate::old::Kept;
use crate::program::Program;
use crate::setting::Setting;

/// The rules an administrator adds, over the four every password keeps
/// ([`Secret::chosen`]). Empty means none. What a box kept before the
/// language came is read as the same rules, written in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Kept")]
pub struct PasswordRules {
    script: String,
}

impl PasswordRules {
    #[must_use]
    pub fn new(script: impl Into<String>) -> PasswordRules {
        PasswordRules {
            script: script.into(),
        }
    }

    #[must_use]
    pub fn script(&self) -> &str {
        &self.script
    }

    fn is_blank(&self) -> bool {
        self.script.trim().is_empty()
    }

    fn flawed(flaw: &Flaw) -> String {
        format!(
            "this box's password rules cannot be read: {}",
            flaw.sentence()
        )
    }

    /// Whether these rules can be saved: the script runs, holds a rule, and
    /// `example` keeps them all and the four every password keeps.
    /// # Errors
    /// With a sentence that says what is wrong.
    pub fn validate(&self, example: &str, setting: Setting<'_>) -> Result<(), String> {
        if self.is_blank() {
            return Ok(());
        }
        let program = Program::read(&self.script).map_err(|flaw| flaw.sentence())?;
        let rules = program
            .judge(example, setting)
            .map_err(|flaw| flaw.sentence())?;
        if rules.is_empty() {
            return Err("write at least one rule \"...\" { ... }".to_string());
        }
        Secret::chosen(example)
            .and_then(|_| Self::keeps(&program, example, setting))
            .map_err(|why| format!("the example password does not fit: {why}"))
    }

    /// Whether each of `people` could choose `example` too, so rules that name
    /// somebody never leave them without a password. Only a script that
    /// mentions `name` can tell people apart.
    /// # Errors
    /// With the person and the rule their password could not keep.
    pub fn suit<'a>(
        &self,
        example: &str,
        setting: Setting<'_>,
        people: impl IntoIterator<Item = &'a str>,
    ) -> Result<(), String> {
        if !self.script.contains("name") {
            return Ok(());
        }
        let program = Program::read(&self.script).map_err(|flaw| flaw.sentence())?;
        people.into_iter().try_for_each(|name| {
            Self::keeps(&program, example, setting.of(name))
                .map_err(|why| format!("the example password would not do for {name}: {why}"))
        })
    }

    /// Whether `password` keeps every rule. Rules that cannot be read let
    /// no password through: an administrator meant something by them.
    /// # Errors
    /// With the sentence of the first rule it breaks.
    pub fn keep(&self, password: &str, setting: Setting<'_>) -> Result<(), String> {
        if self.is_blank() {
            return Ok(());
        }
        let program = Program::read(&self.script).map_err(|flaw| Self::flawed(&flaw))?;
        Self::keeps(&program, password, setting)
    }

    fn keeps(program: &Program, password: &str, setting: Setting<'_>) -> Result<(), String> {
        let rules = program
            .judge(password, setting)
            .map_err(|flaw| Self::flawed(&flaw))?;
        match rules.iter().find(|rule| !rule.kept()) {
            None => Ok(()),
            Some(broken) => Err(format!(
                "password does not keep this box's rule: {}",
                broken.says()
            )),
        }
    }
}
