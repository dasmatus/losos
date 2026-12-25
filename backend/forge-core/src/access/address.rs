//! Which repository, or whose wiki, a clone address names.

use crate::Names;

/// `<owner>/<name>.git` or `<owner>/<name>.wiki.git`, its names checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(parts, build)]
pub struct Address<'a> {
    owner: &'a str,
    /// The repository, without `.git` and without `.wiki`.
    name: &'a str,
    /// The repository's wiki rather than its code.
    wiki: bool,
}

impl<'a> Address<'a> {
    /// `<name>.wiki.git` is the wiki of `<name>`, read and written by
    /// whoever may read and write the repository. `None` for a name no
    /// repository can have.
    #[must_use]
    pub fn parse(owner: &'a str, repo: &'a str) -> Option<Address<'a>> {
        let name = Names::strip_git(repo);
        let (name, wiki) = match Names::wiki_of(name) {
            Some(base) => (base, true),
            None => (name, false),
        };
        Some(Address {
            owner: Names::owner(owner).ok()?,
            name: Names::repo(name).ok()?,
            wiki,
        })
    }
}

#[cfg(test)]
mod tests;
