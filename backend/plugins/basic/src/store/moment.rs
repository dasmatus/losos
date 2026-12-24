//! Days and times of the Store, which the box writes in ISO 8601.

use alloc::{format, string::String};

/// How long a signed link lives.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Expiry {
    Day,
    Week,
    Month,
    Never,
}

impl Expiry {
    pub(super) fn every() -> [Self; 4] {
        [Self::Day, Self::Week, Self::Month, Self::Never]
    }

    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Never => "never",
        }
    }

    /// The expiry a form names; a week for a word that names none.
    pub(super) fn named(word: Option<&str>) -> Self {
        Self::every()
            .into_iter()
            .find(|expiry| Some(expiry.id()) == word)
            .unwrap_or(Self::Week)
    }

    /// When a link made `now` (seconds since 1970) stops working.
    pub(super) fn after(self, now: u64) -> Option<String> {
        let days = match self {
            Self::Day => 1,
            Self::Week => 7,
            Self::Month => 30,
            Self::Never => return None,
        };
        Some(Moment(now + days * 86_400).iso())
    }
}

/// Seconds since 1970, in UTC.
pub(super) struct Moment(pub(super) u64);

impl Moment {
    /// `2026-12-21T14:03:00Z`; the days are counted in the civil calendar
    /// from 1 March of year 0, so a leap day is a year's last.
    pub(super) fn iso(&self) -> String {
        let (days, seconds) = (self.0 / 86_400 + 719_468, self.0 % 86_400);
        let (era, day_of_era) = (days / 146_097, days % 146_097);
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let from_march = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * from_march + 2) / 5 + 1;
        let month = if from_march < 10 {
            from_march + 3
        } else {
            from_march - 9
        };
        let year = era * 400 + year_of_era + u64::from(month <= 2);
        let (hour, minute, second) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
    }

    /// The day of a time the box wrote.
    pub(super) fn day(iso: &str) -> &str {
        iso.split('T').next().unwrap_or(iso)
    }
}

#[cfg(test)]
mod tests {
    use super::{Expiry, Moment};

    #[test]
    fn times_are_written_as_the_box_reads_them() {
        assert_eq!(Moment(0).iso(), "1970-01-01T00:00:00Z");
        assert_eq!(Moment(951_782_400).iso(), "2000-02-29T00:00:00Z");
        assert_eq!(Moment(1_798_812_185).iso(), "2027-01-01T14:03:05Z");
        assert_eq!(Moment::day("2026-12-21T14:03:00Z"), "2026-12-21");
    }

    #[test]
    fn a_link_lives_as_long_as_was_picked() {
        assert_eq!(
            Expiry::Day.after(0).as_deref(),
            Some("1970-01-02T00:00:00Z")
        );
        assert_eq!(
            Expiry::named(Some("month")).after(0).as_deref(),
            Some("1970-01-31T00:00:00Z")
        );
        assert_eq!(Expiry::Never.after(0), None);
        assert!(Expiry::named(Some("year")) == Expiry::Week);
    }
}
