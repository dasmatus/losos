//! How much Mesh CI keeps, and for how long.

/// The sizes a job keeps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cap {
    /// The largest commit tree a job carries: the edge's own cap.
    ArchiveBytes = 24 * 1024 * 1024,
    /// The most of a job's log the box keeps.
    LogBytes = 4 * 1024 * 1024,
}

impl Cap {
    #[must_use]
    pub fn get(self) -> u64 {
        self as u64
    }

    /// The part of `text` a log of `have` bytes still takes, and whether
    /// that cuts it. `None`: the log is full.
    #[must_use]
    pub fn log_piece(have: u64, text: &[u8]) -> Option<(&[u8], bool)> {
        let room = Self::LogBytes
            .get()
            .checked_sub(have)
            .filter(|room| *room > 0)?;
        let room = usize::try_from(room).unwrap_or(usize::MAX);
        Some((&text[..text.len().min(room)], text.len() > room))
    }

    /// What a log says where it was cut.
    #[must_use]
    pub fn cut_note() -> &'static str {
        "\n[the log is cut here: it reached its limit]\n"
    }

    /// At `now`, in Unix seconds, runs that finished before this are
    /// forgotten: 30 days ago.
    #[must_use]
    pub fn runs_kept_since(now: i64) -> i64 {
        now - 30 * 24 * 3600
    }
}
