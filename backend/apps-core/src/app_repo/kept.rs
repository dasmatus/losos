//! The fixed names in an app's repository.
//!
//! The repository is made private, because `/repos/` goes through the
//! master-proxy tunnel when the owner turns that on. A visibility the owner
//! changes later stays.

/// What every app repository has under the same name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// The branch the versions are kept on.
    Branch,
    /// The branch's full name, as git's plumbing takes it.
    Head,
    /// The app's source.
    Source,
    /// The app's name, summary and the request the builder was given.
    Meta,
    /// What the repository is and how to change the app from a clone.
    Readme,
    /// What a fresh repository on LosOS Repos is described as.
    Description,
}

impl Kept {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Branch => "main",
            Self::Head => "refs/heads/main",
            Self::Source => "app.jsx",
            Self::Meta => "losos-app.json",
            Self::Readme => "README.md",
            Self::Description => {
                "An app of yours on this LosOS box. Push a change to app.jsx and the box \
                 checks it and runs it."
            }
        }
    }
}
