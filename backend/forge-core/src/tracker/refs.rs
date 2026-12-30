//! The words that tie text to issues: `LOS-12`, `#12` and `owner/repo#12`
//! name an issue, and a closing word before them (`Fixes LOS-12`,
//! `closes #3, #4`) says the commit or pull request finishes it. `Replaces
//! #12` closes pull request 12 too. `@eva` mentions a person. What is inside
//! a fenced code block names nothing.

use super::Keys;
use crate::Names;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

mod closing;
mod people;
mod prose;

use closing::Closing;
pub use people::People;
use prose::Prose;

/// Which issue a reference points at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Target {
    /// `LOS-12`.
    Key(String, i64),
    /// `#12`, in the repository the text belongs to.
    Local(i64),
    /// `matus/site#12`.
    Repo(String, String, i64),
}

impl Target {
    fn number(digits: &str) -> Option<i64> {
        if digits.is_empty() || digits.len() > 9 || !digits.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        digits.parse().ok().filter(|n| *n > 0)
    }

    fn of_word(word: &str) -> Option<Target> {
        if let Some(n) = word.strip_prefix('#') {
            return Self::number(n).map(Target::Local);
        }
        if let Some((repo, n)) = word.split_once('#') {
            let (owner, name) = repo.split_once('/')?;
            let n = Self::number(n)?;
            if Names::owner(owner).is_err() || Names::repo(name).is_err() {
                return None;
            }
            return Some(Target::Repo(owner.to_string(), name.to_string(), n));
        }
        // A key is written upper case; `fix-3` in a sentence is not one.
        let (key, n) = word.rsplit_once('-')?;
        if key.chars().any(|c| c.is_ascii_lowercase()) {
            return None;
        }
        let (key, n) = Keys::parse(&format!("{key}-{n}"))?;
        Some(Target::Key(key, n))
    }

    /// The issue a branch is named after: `los-12-backup` and
    /// `matus/LOS-12` name one too.
    #[must_use]
    pub fn of_branch(branch: &str) -> Option<Target> {
        let leaf = branch.rsplit(['/', ':']).next().unwrap_or(branch);
        let mut parts = leaf.split(['-', '_']);
        let (key, n) = (parts.next()?, parts.next()?);
        let (key, n) = Keys::parse(&format!("{key}-{n}"))?;
        Some(Target::Key(key, n))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Reference {
    target: Target,
    /// A closing word came before it.
    closes: bool,
    /// The closing word was `Replaces`, which closes a pull request as well.
    replaces: bool,
}

impl Reference {
    fn said(target: Target, closing: Option<Closing>) -> Self {
        Reference {
            target,
            closes: closing.is_some(),
            replaces: closing == Some(Closing::Replaces),
        }
    }

    /// Named again: what either place says counts.
    fn join(&mut self, again: &Reference) {
        self.closes |= again.closes;
        self.replaces |= again.replaces;
    }

    /// What keeps a list going after a closing word: `Fixes #1, #2 and #3`.
    fn is_joiner(word: &str) -> bool {
        matches!(word, "and" | "&" | "+")
    }

    /// Every issue `text` names, once each, in the order first named. One
    /// named both ways closes.
    #[must_use]
    pub fn all_in(text: &str) -> Vec<Reference> {
        let mut out: Vec<Reference> = Vec::new();
        for line in Prose::lines(text) {
            let mut closing = None;
            for raw in line.split_whitespace() {
                // `Fixes:` and `fixes,` are the word too.
                let word = Prose::bare(raw);
                if word.is_empty() {
                    continue;
                }
                if let Some(said) = Closing::of_word(&word.to_ascii_lowercase()) {
                    closing = Some(said);
                    continue;
                }
                if let Some(target) = Target::of_word(word) {
                    let found = Self::said(target, closing);
                    match out.iter_mut().find(|r| r.target == found.target) {
                        Some(named) => named.join(&found),
                        None => out.push(found),
                    }
                    // A list goes on while the reference ends in a comma.
                    if !raw.ends_with(',') && raw != word {
                        closing = None;
                    }
                    continue;
                }
                if Self::is_joiner(&word.to_ascii_lowercase()) {
                    continue;
                }
                closing = None;
            }
        }
        out
    }

    /// The issues a pull request names, in its title, its description and
    /// the name of its branch.
    #[must_use]
    pub fn of_pull(title: &str, body: &str, branch: Option<&str>) -> Vec<Reference> {
        let mut refs = Self::all_in(&format!("{title}\n\n{body}"));
        if let Some(target) = branch.and_then(Target::of_branch) {
            if !refs.iter().any(|r| r.target == target) {
                refs.push(Self::said(target, None));
            }
        }
        refs
    }
}

#[cfg(test)]
mod tests;
