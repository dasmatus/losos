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
            Some(unit) if unit.starts_with("losos-app-") => "losos-app-.service".to_owned(),
            Some(unit) => unit.unit_template(),
            None => self.process.clone().unwrap_or_default(),
        }
    }
}
