//! Why the page gets nothing, in the words it shows.

/// What there is not, or what someone who can see it may not do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    NoRun,
    NoJob,
    NoArtifact,
    NoRepository,
    /// They read the run's repository, and do not write to it.
    RunReadOnly,
    /// They read the repository, and do not write to it.
    RepositoryReadOnly,
    /// Lending is the whole box's setting.
    LendingNotYours,
}

impl Denied {
    /// The HTTP status it answers with.
    #[must_use]
    pub fn status(self) -> u16 {
        match self {
            Self::NoRun | Self::NoJob | Self::NoArtifact | Self::NoRepository => 404,
            Self::RunReadOnly | Self::RepositoryReadOnly | Self::LendingNotYours => 403,
        }
    }

    #[must_use]
    pub fn message(self) -> &'static str {
        match self {
            Self::NoRun => "There is no such run.",
            Self::NoJob => "There is no such job.",
            Self::NoArtifact => "There is no such artifact.",
            Self::NoRepository => "There is no such repository.",
            Self::RunReadOnly => "Starting and stopping runs takes write access to the repository.",
            Self::RepositoryReadOnly => "Running a workflow takes write access to the repository.",
            Self::LendingNotYours => "Only an administrator lends this box's runner.",
        }
    }
}
