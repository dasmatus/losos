//! What is wrong with a script, and where.

use alloc::{
    boxed::Box,
    format,
    string::{String, ToString},
};

use rhai::{Dynamic, EvalAltResult, ParseError, Position};

/// Why a script could not be read or run. It never quotes the password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flaw {
    line: Option<usize>,
    column: Option<usize>,
    says: String,
}

impl Flaw {
    pub(crate) fn new(says: impl Into<String>) -> Flaw {
        Flaw {
            line: None,
            column: None,
            says: says.into(),
        }
    }

    fn at(position: Position, says: String) -> Flaw {
        Flaw {
            line: position.line(),
            column: position.position(),
            says,
        }
    }

    /// The line it is on, from 1, where that is known.
    #[must_use]
    pub fn line(&self) -> Option<usize> {
        self.line
    }

    /// The letter of that line it starts at, from 1.
    #[must_use]
    pub fn column(&self) -> Option<usize> {
        self.column
    }

    /// What is wrong, without the line.
    #[must_use]
    pub fn says(&self) -> &str {
        &self.says
    }

    /// The whole of it as one sentence.
    #[must_use]
    pub fn sentence(&self) -> String {
        match self.line {
            Some(line) => format!("line {line}: {}", self.says),
            None => self.says.clone(),
        }
    }
}

impl From<ParseError> for Flaw {
    fn from(why: ParseError) -> Flaw {
        Flaw::at(why.position(), why.err_type().to_string())
    }
}

/// Some of Rhai's own messages carry the value a step failed on, which may
/// be the password: only those that cannot are passed on.
impl From<Box<EvalAltResult>> for Flaw {
    fn from(why: Box<EvalAltResult>) -> Flaw {
        let inner = why.unwrap_inner();
        let position = inner.position().or_else(why.position());
        let says = match inner {
            EvalAltResult::ErrorRuntime(own, _) if own.is::<Note>() => {
                own.clone().cast::<Note>().says
            }
            EvalAltResult::ErrorTooManyOperations(_) => "the rules take too many steps".to_string(),
            EvalAltResult::ErrorFunctionNotFound(name, _)
            | EvalAltResult::ErrorVariableNotFound(name, _) => format!("there is no {name}"),
            EvalAltResult::ErrorMismatchDataType(wanted, got, _) => {
                format!("this needs {wanted}, not {got}")
            }
            EvalAltResult::ErrorDataTooLarge(..) => {
                "a text or a list grows too large here".to_string()
            }
            _ => "this step fails, so the rule has no answer".to_string(),
        };
        Flaw::at(position, says)
    }
}

/// A sentence of ours on its way through Rhai, told apart from its own.
#[derive(Debug, Clone)]
pub(crate) struct Note {
    says: String,
}

impl Note {
    /// Stops a script with a sentence of ours.
    pub(crate) fn stop<Answer>(says: impl Into<String>) -> Result<Answer, Box<EvalAltResult>> {
        Self::stop_at(says, Position::NONE)
    }

    pub(crate) fn stop_at<Answer>(
        says: impl Into<String>,
        position: Position,
    ) -> Result<Answer, Box<EvalAltResult>> {
        let note = Dynamic::from(Note { says: says.into() });
        Err(Box::new(EvalAltResult::ErrorRuntime(note, position)))
    }
}
