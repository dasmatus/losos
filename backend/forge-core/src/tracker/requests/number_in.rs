//! Which repository a new issue also gets a number in.

use super::repo_name::RepoName;
use crate::access::Refusal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberIn<'a> {
    /// The project's repository, when it has exactly one.
    Only,
    Nowhere,
    /// This one, by its owner and name.
    Named(&'a str, &'a str),
}

impl<'a> NumberIn<'a> {
    pub(super) fn asked(repo: Option<&'a str>) -> Result<NumberIn<'a>, Refusal> {
        match repo {
            None => Ok(NumberIn::Only),
            Some("") => Ok(NumberIn::Nowhere),
            Some(repo) => RepoName::split(repo).map(|(owner, name)| NumberIn::Named(owner, name)),
        }
    }

    /// The one repository of a project linked to `linked`.
    #[must_use]
    pub fn only(linked: &[i64]) -> Option<i64> {
        match linked {
            [only] => Some(*only),
            _ => None,
        }
    }

    /// Whether the project linked to `linked` can number in `repo`.
    ///
    /// # Errors
    /// When the repository is not linked to it.
    pub fn check_linked(linked: &[i64], repo: i64) -> Result<(), Refusal> {
        if linked.contains(&repo) {
            Ok(())
        } else {
            Err(Refusal::bad(
                "That repository is not linked to this project.",
            ))
        }
    }
}

#[cfg(test)]
mod tests;
