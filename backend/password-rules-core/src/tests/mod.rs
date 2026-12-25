use alloc::{format, string::String, vec::Vec};

use crate::{PasswordRules, Program, Setting};

mod assist;
mod examples;
mod language;
mod old;
mod saving;

/// What the tests ask again and again.
struct Ask;

impl Ask {
    fn eva() -> Setting<'static> {
        Setting::new("eva", 1_766_430_000)
    }

    /// Which rules of `script` the password keeps, or the flaw.
    fn judged(script: &str, password: &str) -> Result<Vec<bool>, String> {
        let program = Program::read(script).map_err(|flaw| flaw.sentence())?;
        let rules = program
            .judge(password, Self::eva())
            .map_err(|flaw| flaw.sentence())?;
        Ok(rules.iter().map(crate::Outcome::kept).collect())
    }

    /// Whether the password keeps one rule with this body.
    fn kept(body: &str, password: &str) -> Result<bool, String> {
        Self::judged(&format!("rule \"it\" {{ {body} }}"), password).map(|all| all == [true])
    }

    fn saved(script: &str, example: &str) -> Result<(), String> {
        PasswordRules::new(script).validate(example, Self::eva())
    }
}
