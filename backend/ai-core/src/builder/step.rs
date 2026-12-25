//! The steps of a build, as the page shows them.

use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

/// What a step of a build is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    /// The model writes the first answer.
    Write,
    /// The box checks what it wrote.
    Check,
    /// The page tries the app.
    Try,
    /// The model writes again, fixing what was found.
    Fix,
}

/// One step of a build, as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step {
    pub kind: StepKind,
    /// Still under way.
    pub running: bool,
    /// What it found wrong, as sentences; none when it found nothing.
    pub problems: Vec<String>,
    /// For a try: what the app showed, a line per element.
    pub shown: Vec<String>,
    /// For a try: no page was open to try the app in.
    pub skipped: bool,
    pub started_at: u64,
}

impl Step {
    /// A step that starts at `now`.
    #[must_use]
    pub fn new(kind: StepKind, now: u64) -> Step {
        Step {
            kind,
            running: true,
            problems: Vec::new(),
            shown: Vec::new(),
            skipped: false,
            started_at: now,
        }
    }
}

/// An app the build asks the page to try: the compiled code, and the id the
/// page's report names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trial {
    pub id: String,
    pub code: String,
}
