//! The limits on reports, reasons and the log.

/// How much of each thing moderation takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// Reports kept in all; the oldest closed one goes first.
    Reports,
    /// Open reports one person may have at a time.
    OpenPerReporter,
    /// The longest reference a report takes, in bytes.
    Reference,
    /// The longest note a report takes, in characters.
    Note,
    /// The longest reason a moderator gives, in characters.
    Reason,
    /// The minutes a hold runs by itself at most: a year.
    HoldMinutes,
    /// Log lines `GET /api/moderation` shows.
    LogShown,
}

impl Limit {
    #[must_use]
    pub fn value(self) -> usize {
        match self {
            Limit::Reports => 500,
            Limit::OpenPerReporter => 20,
            Limit::Reference => 512,
            Limit::Note => 1000,
            Limit::Reason => 300,
            Limit::HoldMinutes => 366 * 24 * 60,
            Limit::LogShown => 200,
        }
    }
}
