//! A script as one text of a code editor.

use alloc::{string::String, vec, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Part, Place};

use super::Assist;
use crate::{Program, Setting};

/// A script being written. `now` is in seconds since 1970, which a rule may
/// ask for.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(new)]
pub struct Written {
    script: String,
    now: u64,
}

impl Language for Written {
    fn place(&self) -> Place<'_> {
        Place::new(&self.script)
    }

    fn fence(&self) -> &'static str {
        "rhai"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        Assist::new(&self.script).offers(at)
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        Assist::new(&self.script).hover(at)
    }

    fn call(&self, at: usize) -> Option<Call> {
        Assist::new(&self.script).call(at)
    }

    /// The one mistake a script is refused for. Some show only when a rule
    /// runs, so the rules judge a made-up password.
    fn flaws(&self) -> Vec<Flaw> {
        if self.script.trim().is_empty() {
            return Vec::new();
        }
        let setting = Setting::new("jan", self.now);
        let judged = Program::read(&self.script)
            .and_then(|program| program.judge("Correct-Horse-Battery-9", setting));
        let (line, column, says) = match &judged {
            Ok(outcomes) if !outcomes.is_empty() => return Vec::new(),
            Ok(_) => (None, None, "write at least one rule \"...\" { ... }"),
            Err(flaw) => (flaw.line(), flaw.column(), flaw.says()),
        };
        let at = Assist::new(&self.script).mark(line.unwrap_or(1), column.unwrap_or(1));
        vec![Flaw::error(at, says)]
    }

    fn parts(&self) -> Vec<Part> {
        Assist::new(&self.script).sentences()
    }
}
