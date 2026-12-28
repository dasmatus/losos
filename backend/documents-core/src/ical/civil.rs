//! Dates of the proleptic Gregorian calendar, and day numbers.

/// A date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(month, day), parts, build)]
pub(super) struct Civil {
    year: i64,
    month: i64,
    day: i64,
}

impl Civil {
    pub(super) fn new(year: i64, month: i64, day: i64) -> Civil {
        Civil { year, month, day }
    }

    /// Days since 1970-01-01.
    pub(super) fn days(self) -> i64 {
        let year = if self.month <= 2 {
            self.year - 1
        } else {
            self.year
        };
        let era = if year >= 0 { year } else { year - 399 } / 400;
        let year_of_era = year - era * 400;
        let shifted = (self.month + 9) % 12;
        let day_of_year = (153 * shifted + 2) / 5 + self.day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// The date of a day number from [`Civil::days`].
    pub(super) fn of_days(days: i64) -> Civil {
        let shifted = days + 719_468;
        let era = if shifted >= 0 {
            shifted
        } else {
            shifted - 146_096
        } / 146_097;
        let day_of_era = shifted - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let from_march = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * from_march + 2) / 5 + 1;
        let month = if from_march < 10 {
            from_march + 3
        } else {
            from_march - 9
        };
        let year = year_of_era + era * 400;
        Civil::new(if month <= 2 { year + 1 } else { year }, month, day)
    }

    /// The day of the week of a day number, Monday 0 to Sunday 6.
    pub(super) fn weekday(days: i64) -> i64 {
        // 1970-01-01 was a Thursday.
        (days + 3).rem_euclid(7)
    }

    /// How many days the date's month has.
    pub(super) fn month_len(self) -> i64 {
        let year = self.year;
        match self.month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
            _ => 28,
        }
    }

    /// Whether the month and the day exist.
    pub(super) fn is_real(self) -> bool {
        (1..=12).contains(&self.month) && self.day >= 1 && self.day <= self.month_len()
    }
}
