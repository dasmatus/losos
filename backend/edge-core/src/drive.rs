//! What a scan's result means for the tunnel units.

/// What to do to the tunnel units after a scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drive {
    /// A path is set and it is new, or the units were stopped: start them
    /// against it (a restart starts a stopped unit too).
    Restart,
    /// No edge in reach and the units have not been told yet: stop them.
    Stop,
    /// Nothing changed since the last scan.
    Nothing,
}

impl Drive {
    /// The decision, from what the previous scan left on disk (`prev_env`,
    /// the env file's content if it existed; `had_none`, whether the marker
    /// was there) and what this scan rendered (`next_env`, `None` for no path).
    #[must_use]
    pub fn decide(prev_env: Option<&str>, had_none: bool, next_env: Option<&str>) -> Self {
        match next_env {
            Some(next) if had_none || prev_env != Some(next) => Drive::Restart,
            Some(_) => Drive::Nothing,
            None if had_none => Drive::Nothing,
            None => Drive::Stop,
        }
    }
}
