//! What can go wrong, and an answer that may be missing.

/// Why a statement or a file was refused.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Query returned no rows")]
    QueryReturnedNoRows,
    /// A rule of the table: unique, foreign key, not null or check.
    #[error("{0}")]
    Constraint(String),
    /// Somebody else is writing, and the wait for them ran out.
    #[error("{0}")]
    Busy(String),
    #[error("column {column}: {why}")]
    Column { column: String, why: String },
    /// A file this engine must not write to, or one it found damaged.
    #[error("{path}: {why}")]
    File { path: String, why: String },
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Engine(turso::Error),
}

pub type Result<Out> = std::result::Result<Out, Error>;

impl Error {
    pub(crate) fn file(path: &std::path::Path, why: impl Into<String>) -> Self {
        Self::File {
            path: path.display().to_string(),
            why: why.into(),
        }
    }

    /// Whether a row with the same key was there already.
    #[must_use]
    pub fn is_unique(&self) -> bool {
        matches!(self, Self::Constraint(why) if why.contains("UNIQUE") || why.contains("PRIMARY KEY"))
    }

    /// Whether any rule of the table refused the change.
    #[must_use]
    pub fn is_constraint(&self) -> bool {
        matches!(self, Self::Constraint(_))
    }
}

impl From<turso::Error> for Error {
    fn from(error: turso::Error) -> Self {
        match error {
            turso::Error::Constraint(why) => Self::Constraint(why),
            turso::Error::Busy(why) | turso::Error::BusySnapshot(why) => Self::Busy(why),
            turso::Error::QueryReturnedNoRows => Self::QueryReturnedNoRows,
            other => Self::Engine(other),
        }
    }
}

/// `None` in place of [`Error::QueryReturnedNoRows`].
pub trait OptionalExtension<Out> {
    /// # Errors
    /// Every other error.
    fn optional(self) -> Result<Option<Out>>;
}

impl<Out> OptionalExtension<Out> for Result<Out> {
    fn optional(self) -> Result<Option<Out>> {
        match self {
            Ok(found) => Ok(Some(found)),
            Err(Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(error),
        }
    }
}
