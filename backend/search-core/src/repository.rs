//! Which folders under the repositories' root are searched.

/// The names of owners and repositories on disk.
pub struct RepositoryName;

impl RepositoryName {
    /// The names LosOS Repos allows (`losos_forge_core::Names`), and they go into a URL.
    #[must_use]
    pub fn plain(name: &str) -> bool {
        !name.is_empty()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    }

    /// The repository a folder holds: `<name>.git`, and no wiki's.
    #[must_use]
    pub fn of_folder(folder: &str) -> Option<&str> {
        let name = folder.strip_suffix(".git")?;
        let wiki = name
            .rsplit_once('.')
            .is_some_and(|(_, extension)| extension == "wiki");
        (!wiki && Self::plain(name)).then_some(name)
    }
}

#[cfg(test)]
mod tests {
    use super::RepositoryName;

    #[test]
    fn wikis_and_odd_names_are_left_out() {
        assert_eq!(RepositoryName::of_folder("books.git"), Some("books"));
        assert_eq!(RepositoryName::of_folder("my.site.git"), Some("my.site"));
        for folder in ["books.wiki.git", "books", ".git", "a b.git"] {
            assert_eq!(RepositoryName::of_folder(folder), None, "{folder}");
        }
    }
}
