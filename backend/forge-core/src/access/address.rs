//! Which repository, or whose wiki, a clone address names.

use crate::Names;

/// `<owner>/<name>.git` or `<owner>/<name>.wiki.git`, its names checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address<'a> {
    pub owner: &'a str,
    /// The repository, without `.git` and without `.wiki`.
    pub name: &'a str,
    /// The repository's wiki rather than its code.
    pub wiki: bool,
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
mod tests {
    use super::*;

    #[test]
    fn a_clone_address_names_a_repository_or_its_wiki() {
        let at = |repo| Address::parse("matus", repo).map(|a| (a.name, a.wiki));
        assert_eq!(at("notes"), Some(("notes", false)));
        assert_eq!(at("notes.git"), Some(("notes", false)));
        assert_eq!(at("notes.wiki.git"), Some(("notes", true)));
        assert_eq!(at("notes.wiki"), Some(("notes", true)));
        assert_eq!(at("..git"), None);
        assert_eq!(Address::parse("api", "notes"), None);
    }
}
