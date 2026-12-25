//! How much of a calendar is read, so a hostile feed cannot make one event
//! cost without end.

/// The most of each thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    /// Characters a summary, place or description keeps.
    Text = 8000,
    /// Attendees an event keeps.
    People = 100,
    /// Reminders an event keeps.
    Alarms = 8,
    /// Periods one expansion walks through.
    Steps = 20_000,
    /// Occurrences one expansion returns.
    Occurrences = 2000,
    /// Seconds a wall clock in any zone may be from UTC, with room to spare.
    ZoneSlack = 86_400,
}

impl Bound {
    #[must_use]
    pub fn count(self) -> usize {
        self as usize
    }

    #[must_use]
    pub fn seconds(self) -> i64 {
        self as i64
    }
    /// The window from `from` to `to`, wider by this many seconds each way.
    #[must_use]
    pub fn around(self, from: i64, to: i64) -> (i64, i64) {
        (from - self.seconds(), to + self.seconds())
    }
}
