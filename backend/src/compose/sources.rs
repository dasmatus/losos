//! Where the box keeps the Compose files people write: one place for an app
//! and one for a Store service, each with the last text that worked.

use crate::apps::Phase;
use losos_apps_core::compose::AppSource;

/// What a Compose file runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SourceOf<'a> {
    /// An app, by its release.
    App(&'a str),
    /// A service of the Store, by its `ins-…`.
    Service(&'a str),
}

/// Which of its texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Edition {
    /// The one that was saved last.
    Saved,
    /// The one before it that ran, for when the saved one does not.
    Worked,
    /// The Store's own for a service, which the box makes from its record.
    Stores,
}

/// The effects behind the Compose editor.
pub trait ComposeSources {
    /// The text and files of `of`, or `None` when the box has none.
    ///
    /// # Errors
    /// They are there but cannot be read.
    fn load_source(
        &mut self,
        of: SourceOf<'_>,
        edition: Edition,
    ) -> anyhow::Result<Option<AppSource>>;

    /// Save them where the job reads them, whole or not at all. With
    /// `worked`, what was there ran, and is kept as [`Edition::Worked`].
    ///
    /// # Errors
    /// The files cannot be written.
    fn save_source(
        &mut self,
        of: SourceOf<'_>,
        source: &AppSource,
        worked: bool,
    ) -> anyhow::Result<()>;

    /// Forget the texts people saved for `of`.
    ///
    /// # Errors
    /// The files cannot be removed.
    fn drop_source(&mut self, of: SourceOf<'_>) -> anyhow::Result<()>;

    /// How the last start of the Store service `id` went.
    fn service_phase(&mut self, id: &str) -> Phase;

    /// Say that a new start of the Store service `id` was asked for.
    ///
    /// # Errors
    /// The file cannot be written.
    fn service_asked(&mut self, id: &str) -> anyhow::Result<()>;
}
