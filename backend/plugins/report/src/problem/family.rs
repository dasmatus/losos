//! What a problem's unit counts as when problems are told apart: every app
//! has units of its own, and one fault in two apps is one problem.

use super::Problem;
use crate::ReportText;
use alloc::{borrow::ToOwned, string::String};

impl Problem {
    /// The unit without the part that names one app or instance
    /// (`losos-app-.service`, `losos-store-sync@.service`), or the process.
    pub(super) fn family(&self) -> String {
        match &self.unit {
            Some(unit) => Self::family_of(unit),
            None => self.process.clone().unwrap_or_default(),
        }
    }

    fn family_of(unit: &str) -> String {
        if unit.starts_with("losos-app-") {
            return "losos-app-.service".to_owned();
        }
        unit.unit_template()
    }

    /// Whether `unit` going wrong is this problem.
    #[must_use]
    pub fn is_about(&self, unit: &str) -> bool {
        let own = self.unit.as_deref();
        own.is_some_and(|own| Self::family_of(own) == Self::family_of(unit))
    }
}
