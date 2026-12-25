//! A script that has been read, ready to be run on passwords.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use rhai::{Engine, Scope, AST, INT};

use crate::engine::{Board, Language};
use crate::flaw::Flaw;
use crate::limits::Limit;
use crate::setting::Setting;

/// One rule and whether a password keeps it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Outcome {
    says: String,
    kept: bool,
}

impl Outcome {
    pub(crate) fn new(says: &str, kept: bool) -> Outcome {
        Outcome {
            says: says.to_string(),
            kept,
        }
    }

    /// The administrator's sentence for the rule.
    #[must_use]
    pub fn says(&self) -> &str {
        &self.says
    }

    #[must_use]
    pub fn kept(&self) -> bool {
        self.kept
    }
}

pub struct Program {
    engine: Engine,
    script: AST,
    board: Board,
}

impl fmt::Debug for Program {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Program").finish_non_exhaustive()
    }
}

impl Program {
    /// Reads a script without running it.
    /// # Errors
    /// With what is wrong and the line it is on.
    pub fn read(script: &str) -> Result<Program, Flaw> {
        if script.len() > Limit::ScriptBytes.size() {
            let most = Limit::ScriptBytes.size() / 1024;
            return Err(Flaw::new(format!("the rules are at most {most} KiB")));
        }
        let board = Board::default();
        let engine = Language::engine(&board).map_err(Flaw::new)?;
        // Named and not yet given, so a misspelt name is refused here.
        let mut names = Scope::new();
        for name in ["password", "name", "now", "year"] {
            names.push(name, ());
        }
        let script = engine.compile_with_scope(&names, script)?;
        Ok(Program {
            engine,
            script,
            board,
        })
    }

    /// Runs the script on a password: every rule in the order it stands.
    /// # Errors
    /// With what stopped it and the line it is on.
    pub fn judge(&self, password: &str, setting: Setting<'_>) -> Result<Vec<Outcome>, Flaw> {
        self.board.borrow_mut().clear();
        let mut scope = Scope::new();
        scope
            .push_constant("password", password.to_string())
            .push_constant("name", setting.name().to_string())
            .push_constant("now", INT::try_from(setting.now()).unwrap_or(INT::MAX))
            .push_constant("year", setting.year());
        self.engine
            .run_ast_with_scope(&mut scope, &self.script)
            .map_err(Flaw::from)?;
        Ok(self.board.take())
    }
}
