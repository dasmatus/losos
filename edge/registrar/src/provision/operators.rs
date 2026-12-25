//! Who may run an edge.

use super::{Operator, Operators, OPERATORS_JSON};
use miette::IntoDiagnostic;
use miette::WrapErr;
use miette::{miette, Result};

impl Operators {
    /// The list compiled into this binary.
    /// # Errors
    /// When the list does not parse, is empty or names an operator twice.
    pub fn committed() -> Result<Self> {
        Self::parse(OPERATORS_JSON).wrap_err("operators.json compiled into this binary")
    }

    /// Parse and validate: at least one operator, every id non-zero and
    /// unique, every login non-empty. A malformed list is an error, never an
    /// empty list that admits nobody by accident (or everybody by a bug).
    pub(crate) fn parse(json: &str) -> Result<Self> {
        let list: Self = serde_json::from_str(json).into_diagnostic()?;
        if list.operators.is_empty() {
            return Err(miette!("the operator list is empty"));
        }
        let mut seen = std::collections::BTreeSet::new();
        for op in &list.operators {
            if op.github_id == 0 {
                return Err(miette!("operator {:?} has no GitHub id", op.github_login));
            }
            if op.github_login.trim().is_empty() {
                return Err(miette!("operator {} has no login", op.github_id));
            }
            if !seen.insert(op.github_id) {
                return Err(miette!("GitHub id {} is listed twice", op.github_id));
            }
        }
        Ok(list)
    }

    /// The listed operator with this GitHub id, if any.
    #[must_use]
    pub fn find(&self, github_id: u64) -> Option<&Operator> {
        self.operators.iter().find(|o| o.github_id == github_id)
    }
}
