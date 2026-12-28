//! What each field of an issue's change says.

use super::IssueFields;
use crate::tracker::Patch;
use alloc::string::String;

impl IssueFields {
    #[must_use]
    pub fn project(&self) -> Option<&str> {
        self.project.as_deref()
    }

    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    #[must_use]
    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    #[must_use]
    pub fn state(&self) -> Option<i64> {
        self.state
    }

    #[must_use]
    pub fn category(&self) -> Option<&str> {
        self.category.as_deref()
    }

    #[must_use]
    pub fn priority(&self) -> Option<i64> {
        self.priority
    }

    #[must_use]
    pub fn estimate(&self) -> &Patch<i64> {
        &self.estimate
    }

    #[must_use]
    pub fn assignee(&self) -> &Patch<String> {
        &self.assignee
    }

    #[must_use]
    pub fn cycle(&self) -> &Patch<i64> {
        &self.cycle
    }

    #[must_use]
    pub fn parent(&self) -> &Patch<String> {
        &self.parent
    }

    #[must_use]
    pub fn due(&self) -> &Patch<String> {
        &self.due
    }

    #[must_use]
    pub fn sort(&self) -> Option<f64> {
        self.sort
    }

    #[must_use]
    pub fn labels(&self) -> Option<&[String]> {
        self.labels.as_deref()
    }

    #[must_use]
    pub fn add_labels(&self) -> &[String] {
        &self.add_labels
    }

    #[must_use]
    pub fn remove_labels(&self) -> &[String] {
        &self.remove_labels
    }
}
