//! Which issues a list is asked for.

use crate::access::Refusal;
use crate::records::IssueFilter;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct IssueQuery {
    /// `open` (the default), `closed` or `all`.
    #[serde(default)]
    pub state: Option<String>,
    /// `issues`, `pulls`, or both when left out.
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
}

impl IssueQuery {
    /// The records to read. `pulls` is what the route itself is about, over
    /// what the query says.
    ///
    /// # Errors
    /// 422 for a word that is none of them.
    pub fn filter(&self, pulls: Option<bool>) -> Result<IssueFilter, Refusal> {
        let closed = match self.state.as_deref() {
            None | Some("open") => Some(false),
            Some("closed") => Some(true),
            Some("all") => None,
            Some(other) => {
                return Err(Refusal::bad(format!(
                    "\"{other}\" is not open, closed or all."
                )))
            }
        };
        let pulls = match (pulls, self.kind.as_deref()) {
            (Some(pulls), _) => Some(pulls),
            (None, None) => None,
            (None, Some("issues")) => Some(false),
            (None, Some("pulls")) => Some(true),
            (None, Some(other)) => {
                return Err(Refusal::bad(format!("\"{other}\" is not issues or pulls.")))
            }
        };
        Ok(IssueFilter { closed, pulls })
    }
}

#[cfg(test)]
mod tests;
