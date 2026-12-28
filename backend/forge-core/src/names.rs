//! Account, repository and branch names, checked first because a name ends
//! up in a path on disk and in every URL. The rules are close to GitHub's,
//! which existing clones were made under: letters, digits, `.`, `-` and
//! `_`, no leading dot, no `.git` at the end. Case is kept for display;
//! uniqueness and the path ignore it.

use alloc::format;
use alloc::string::{String, ToString};

/// How long a name may be, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Longest {
    /// An account. LosOS Login names are shorter still.
    Owner,
    /// A repository, GitHub's limit.
    Repo,
}

impl Longest {
    #[must_use]
    pub fn chars(self) -> usize {
        match self {
            Longest::Owner => 40,
            Longest::Repo => 100,
        }
    }
}

/// The checks a name passes before it reaches a path, a URL or git.
pub struct Names;

impl Names {
    /// Names that are the first segment of a page address under `/repos/`, so
    /// no account may have them (`/repos/settings` is the settings page, not
    /// the account `settings`).
    fn is_page(owner: &str) -> bool {
        matches!(
            owner,
            "api"
                | "assets"
                | "explore"
                | "settings"
                | "new"
                | "admin"
                | "internal"
                | "login"
                | "user"
                | "users"
                | "issues"
                | "pulls"
                | "notifications"
                | "repo"
        )
    }

    fn shape(name: &str, longest: Longest) -> Result<(), String> {
        let max = longest.chars();
        if name.is_empty() {
            return Err("the name is empty".to_string());
        }
        if name.chars().count() > max {
            return Err(format!("the name is longer than {max} characters"));
        }
        if name.starts_with('.') || name.starts_with('-') {
            return Err("the name may not start with a dot or a dash".to_string());
        }
        if !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        {
            return Err(
                "the name may hold letters, digits, dots, dashes and underscores".to_string(),
            );
        }
        if name.contains("..") {
            return Err("the name may not hold two dots in a row".to_string());
        }
        Ok(())
    }

    /// Whether `name` ends in `.<ending>`, whatever its case, with something
    /// in front of the dot.
    fn ends_in(name: &str, ending: &str) -> bool {
        let last = name.rsplit('/').find(|part| !part.is_empty());
        last.and_then(|part| part.rsplit_once('.'))
            .is_some_and(|(stem, end)| !stem.is_empty() && end.eq_ignore_ascii_case(ending))
    }

    /// An account name as LosOS Login or an administrator gave it.
    ///
    /// # Errors
    /// Why the name is refused.
    pub fn owner(name: &str) -> Result<&str, String> {
        Self::shape(name, Longest::Owner)?;
        if Self::is_page(&name.to_ascii_lowercase()) {
            return Err(format!(
                "\"{name}\" is a page of LosOS Repos, not an account"
            ));
        }
        Ok(name)
    }

    /// A repository name, with the `.git` of a clone URL already taken off by
    /// [`Names::strip_git`].
    ///
    /// # Errors
    /// Why the name is refused.
    pub fn repo(name: &str) -> Result<&str, String> {
        Self::shape(name, Longest::Repo)?;
        if Self::ends_in(name, "git") {
            return Err("a repository name may not end in .git".to_string());
        }
        // `<name>.wiki.git` is the wiki of `<name>`, as on GitHub.
        if Self::ends_in(name, "wiki") {
            return Err("a repository name may not end in .wiki".to_string());
        }
        // The names a page address takes for itself below the account.
        if matches!(
            name.to_ascii_lowercase().as_str(),
            "settings" | "repositories"
        ) {
            return Err(format!(
                "\"{name}\" is a page of LosOS Repos, not a repository"
            ));
        }
        Ok(name)
    }

    /// The name of a repository that is to have a folder here. An account
    /// from another box (`eva@kitchenbox.local`) owns none.
    ///
    /// # Errors
    /// Why the owner or the repository name is refused.
    pub fn place<'a>(owner_login: &str, name: &'a str) -> Result<&'a str, String> {
        Self::owner(owner_login).and_then(|_| Self::repo(name))
    }

    /// `notes.wiki` → `notes`: the repository whose wiki a clone URL names.
    #[must_use]
    pub fn wiki_of(name: &str) -> Option<&str> {
        let end = name.len().checked_sub(5)?;
        (name.is_char_boundary(end) && name[end..].eq_ignore_ascii_case(".wiki"))
            .then(|| &name[..end])
    }

    /// `losos-config.git` → `losos-config`, as git clients spell a repository.
    #[must_use]
    pub fn strip_git(name: &str) -> &str {
        name.strip_suffix(".git").unwrap_or(name)
    }

    /// A branch name git would take, checked without running git, so that
    /// none reaches a command line as an option or a revision expression.
    ///
    /// # Errors
    /// That git would not accept the name.
    pub fn branch(name: &str) -> Result<&str, String> {
        let bad = name.is_empty()
            || name.len() > 250
            || name.starts_with('-')
            || name.starts_with('/')
            || name.ends_with('/')
            || name.ends_with('.')
            || Self::ends_in(name, "lock")
            || name.contains("..")
            || name.contains("//")
            || name.contains("@{")
            || name == "@"
            || name.split('/').any(|part| part.starts_with('.'))
            || name.chars().any(|c| {
                c.is_control() || matches!(c, ' ' | '~' | '^' | ':' | '?' | '*' | '[' | '\\')
            });
        if bad {
            Err(format!("\"{name}\" is not a branch name git accepts"))
        } else {
            Ok(name)
        }
    }
}

#[cfg(test)]
mod tests;
