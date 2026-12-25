//! The box's own source, given to the first person made on it: where it is
//! cloned from, what is on record about it, and what the next start does.

mod copies;
mod record;
mod stamp;
mod status;

pub use copies::{Copies, Place};
pub use record::Record;
pub use stamp::Stamp;
pub use status::Status;

use alloc::string::{String, ToString};

/// Where the seed comes from and what it is called.
pub struct Upstream;

impl Upstream {
    /// Where the box clones from, unless the unit says otherwise.
    #[must_use]
    pub fn address() -> &'static str {
        "https://github.com/dasmatus/losos.git"
    }

    /// The repository's name under the first person.
    #[must_use]
    pub fn repo_name() -> &'static str {
        "losos"
    }

    /// What the repository says it is.
    #[must_use]
    pub fn description() -> &'static str {
        "The LosOS source, cloned onto this box."
    }

    /// Whether the service was asked to seed the box, by the address it was
    /// set up with.
    #[must_use]
    pub fn is_set(address: Option<&str>) -> bool {
        address.is_some_and(|url| !url.trim().is_empty())
    }

    /// The address to clone from: the one set up, else the box's own.
    #[must_use]
    pub fn or_default(address: Option<String>) -> String {
        address
            .filter(|url| Self::is_set(Some(url)))
            .unwrap_or_else(|| Self::address().to_string())
    }

    /// The branch a clone's `HEAD` names, `main` where it names none.
    #[must_use]
    pub fn default_branch(head: Option<&str>) -> String {
        head.map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "main".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::Upstream;

    #[test]
    fn an_empty_address_is_none() {
        assert!(!Upstream::is_set(None));
        assert!(!Upstream::is_set(Some(" ")));
        assert!(Upstream::is_set(Some("/srv/losos.git")));
        assert_eq!(Upstream::or_default(Some(" ".into())), Upstream::address());
        assert_eq!(Upstream::or_default(Some("/a".into())), "/a");
    }

    #[test]
    fn a_clone_without_a_head_is_on_main() {
        assert_eq!(Upstream::default_branch(Some("trunk\n")), "trunk");
        assert_eq!(Upstream::default_branch(Some("\n")), "main");
        assert_eq!(Upstream::default_branch(None), "main");
    }
}
