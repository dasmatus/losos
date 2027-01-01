//! A repository's `CODEOWNERS` file: who answers for which files. The format
//! is GitHub's: a pattern and the people after it, one rule on a line, and
//! the last rule that matches a file counts. A file no rule names belongs to
//! the repository's owner.

mod pattern;
#[cfg(test)]
mod tests;

use alloc::string::String;
use alloc::vec::Vec;
use pattern::Pattern;

/// One line of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Rule {
    pattern: Pattern,
    /// Logins, without the `@`. Teams and mail addresses are not kept: a
    /// box has neither teams nor addresses it has checked.
    owners: Vec<String>,
}

impl Rule {
    /// `None` for a comment, an empty line and a pattern of no use here.
    fn read(line: &str) -> Option<Rule> {
        let mut words = Pattern::words(line)
            .into_iter()
            .take_while(|word| !word.starts_with('#'));
        let pattern = Pattern::read(&words.next()?)?;
        let owners = words
            .filter_map(|word| word.strip_prefix('@').map(String::from))
            .filter(|login| !login.is_empty() && !login.contains('/'))
            .collect();
        Some(Rule { pattern, owners })
    }
}

/// The rules of one file, in its order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeOwners {
    rules: Vec<Rule>,
}

impl CodeOwners {
    /// Where the file may be, first found first.
    #[must_use]
    pub fn places() -> [&'static str; 3] {
        [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"]
    }

    /// How many bytes of it are read.
    #[must_use]
    pub fn longest() -> usize {
        256 * 1024
    }

    #[must_use]
    pub fn parse(text: &str) -> CodeOwners {
        CodeOwners {
            rules: text.lines().filter_map(Rule::read).collect(),
        }
    }

    /// The logins that own `path`, as the last rule matching it says.
    #[must_use]
    pub fn of(&self, path: &str) -> &[String] {
        let mut from_the_end = self.rules.iter().rev();
        from_the_end
            .find(|rule| rule.pattern.matches(path))
            .map_or(&[], |rule| &rule.owners)
    }

    /// Everyone the rules name for any of `paths`, once each.
    #[must_use]
    pub fn of_all(&self, paths: &[String]) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for login in paths.iter().flat_map(|path| self.of(path)) {
            if !out.iter().any(|had| had.eq_ignore_ascii_case(login)) {
                out.push(login);
            }
        }
        out
    }

    /// Whether `login` owns every one of `paths`. What no rule gives to
    /// anyone is the `repo_owner`'s, and so is a change to no file at all.
    #[must_use]
    pub fn owns_all(&self, login: &str, repo_owner: &str, paths: &[String]) -> bool {
        let is_repo_owner = login.eq_ignore_ascii_case(repo_owner);
        if paths.is_empty() {
            return is_repo_owner;
        }
        paths.iter().all(|path| match self.of(path) {
            [] => is_repo_owner,
            owners => owners.iter().any(|own| own.eq_ignore_ascii_case(login)),
        })
    }
}
