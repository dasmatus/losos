//! The sentence a problem is told in.

use super::{kind, Problem};
use alloc::format;
use alloc::string::{String, ToString};
use kind::Kind;

impl Problem {
    /// One sentence that says what happened, for the report and the page.
    #[must_use]
    pub fn sentence(&self) -> String {
        let unit = self.unit.as_deref();
        let process = self.process.as_deref();
        match (self.kind, unit, process) {
            (Kind::Failed, Some(u), _) => format!(
                "The service **{u}** failed: `{}`.",
                self.result.as_deref().unwrap_or("failed")
            ),
            (Kind::Crashed, Some(u), _) => format!(
                "The main process of **{u}** crashed with SIG{}.",
                self.signal.as_deref().unwrap_or("?")
            ),
            (Kind::Crashed, None, Some(p)) => format!(
                "The program **{p}** crashed with SIG{}.",
                self.signal.as_deref().unwrap_or("?")
            ),
            (Kind::OutOfMemory, _, Some(p)) => {
                format!("The kernel killed **{p}** because the box ran out of memory.")
            }
            (Kind::StoodStill, _, _) => "The box stood still for more than a minute.".to_string(),
            _ => format!("**{}** stopped.", self.subject()),
        }
    }
}
