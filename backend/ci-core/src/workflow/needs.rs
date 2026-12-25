//! `needs:`, and that no jobs need each other in a circle.

use super::lists::Texts;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{Map, Value};

/// What the jobs of a workflow need. Every name in it is one of `jobs`.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Needs<'a> {
    jobs: &'a Map<String, Value>,
}

impl Needs<'_> {
    /// `needs:` of one job.
    pub(super) fn of(job: &Value) -> Vec<String> {
        Texts::of(job.get("needs")).unwrap_or_default()
    }

    /// Refuses jobs that need each other.
    pub(super) fn cycle_free(&self, order: &[String]) -> Result<(), String> {
        let mut done = Vec::new();
        for id in order {
            self.visit(id, &mut Vec::new(), &mut done)?;
        }
        Ok(())
    }

    fn visit(
        &self,
        id: &str,
        seen: &mut Vec<String>,
        done: &mut Vec<String>,
    ) -> Result<(), String> {
        if done.iter().any(|name| name == id) {
            return Ok(());
        }
        if seen.iter().any(|name| name == id) {
            return Err(format!("jobs need each other in a circle ({id})"));
        }
        seen.push(id.to_string());
        for need in Self::of(&self.jobs[id]) {
            self.visit(&need, seen, done)?;
        }
        seen.pop();
        done.push(id.to_string());
        Ok(())
    }
}
