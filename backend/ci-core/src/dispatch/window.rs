//! The hours of a day a box shares its processor.

/// Two times of day, `HH:MM`. The window may run over midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Window<'a> {
    start: &'a str,
    end: &'a str,
}

impl Window<'_> {
    /// `HH:MM` to minutes after midnight.
    fn minutes(time: &str) -> Option<u32> {
        let (hours, minutes) = time.trim().split_once(':')?;
        let (hours, minutes): (u32, u32) = (hours.parse().ok()?, minutes.parse().ok()?);
        (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
    }

    /// Whether `minute`, counted from local midnight, is inside: the start
    /// is, the end is not. A time that cannot be read holds nothing.
    #[must_use]
    pub fn holds(self, minute: u32) -> bool {
        match (Self::minutes(self.start), Self::minutes(self.end)) {
            (Some(start), Some(end)) if start <= end => start <= minute && minute < end,
            (Some(start), Some(end)) => minute >= start || minute < end,
            _ => false,
        }
    }
}
