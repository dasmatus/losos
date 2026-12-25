//! The filter as a page's address carries it.

use super::Filter;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Deserialize;

/// The query string's form: lists comma separated.
#[derive(Debug, Clone, Default, Deserialize, losos_fields::Fields)]
#[fields(with(category, assignee, priority, key, limit))]
#[serde(default)]
pub struct FilterQuery {
    project: Option<String>,
    category: Option<String>,
    state: Option<String>,
    assignee: Option<String>,
    creator: Option<String>,
    priority: Option<String>,
    label: Option<String>,
    cycle: Option<String>,
    parent: Option<String>,
    due: Option<String>,
    #[serde(rename = "q")]
    words: Option<String>,
    sort: Option<String>,
    key: Option<String>,
    limit: Option<String>,
}

impl FilterQuery {
    fn list(text: Option<&String>) -> Vec<String> {
        text.map_or("", String::as_str)
            .split(',')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(ToString::to_string)
            .collect()
    }

    /// The filter the query string asks for.
    ///
    /// # Errors
    /// Which value is not a number where one is needed.
    pub fn into_filter(self) -> Result<Filter, String> {
        let ints = |s: &Option<String>, what: &str| -> Result<Vec<i64>, String> {
            Self::list(s.as_ref())
                .iter()
                .map(|v| v.parse().map_err(|_| format!("\"{v}\" is not a {what}.")))
                .collect()
        };
        Ok(Filter {
            project: Self::list(self.project.as_ref())
                .into_iter()
                .map(|k| k.to_ascii_uppercase())
                .collect(),
            category: Self::list(self.category.as_ref()),
            state: ints(&self.state, "state")?,
            assignee: Self::list(self.assignee.as_ref()),
            creator: Self::list(self.creator.as_ref()),
            priority: ints(&self.priority, "priority")?,
            label: Self::list(self.label.as_ref()),
            cycle: Self::list(self.cycle.as_ref()),
            parent: self.parent.filter(|p| !p.is_empty()),
            due: self.due.filter(|d| !d.is_empty()),
            words: self.words.filter(|words| !words.trim().is_empty()),
            sort: self.sort.filter(|s| !s.is_empty()),
            key: Self::list(self.key.as_ref())
                .into_iter()
                .map(|k| k.to_ascii_uppercase())
                .collect(),
            limit: match self.limit.as_deref().map(str::trim) {
                None | Some("") => None,
                Some(n) => Some(
                    n.parse::<usize>()
                        .ok()
                        .filter(|n| *n > 0)
                        .ok_or_else(|| format!("\"{n}\" is not a number of issues."))?,
                ),
            },
        })
    }
}
