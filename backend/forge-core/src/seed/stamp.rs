//! A time as the seed's status prints it.

use alloc::format;
use alloc::string::String;

/// RFC 3339 to the second, UTC.
pub struct Stamp;

impl Stamp {
    /// The time `seconds` after the Unix epoch.
    #[must_use]
    pub fn from_unix(seconds: u64) -> String {
        let rest = seconds % 86400;
        let hour = rest / 3600;
        let min = (rest % 3600) / 60;
        let sec = rest % 60;
        let days = i64::try_from(seconds / 86400).unwrap_or(i64::MAX);
        let (year, month, day) = Self::civil_from_days(days);
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
    }

    /// Howard Hinnant's civil-from-days, shifted from Unix epoch.
    fn civil_from_days(days: i64) -> (i32, u32, u32) {
        let days = days + 719_468;
        let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
        let of_era = u32::try_from(days - era * 146_097).unwrap_or(0);
        let year_of_era = (of_era - of_era / 1460 + of_era / 36524 - of_era / 146_096) / 365;
        let year = i32::try_from(year_of_era).unwrap_or(0) + i32::try_from(era).unwrap_or(0) * 400;
        let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * of_year + 2) / 153;
        let day = of_year - (153 * shifted + 2) / 5 + 1;
        let month = if shifted < 10 {
            shifted + 3
        } else {
            shifted - 9
        };
        let year = if month <= 2 { year + 1 } else { year };
        (year, month, day)
    }
}

#[cfg(test)]
mod tests {
    use super::Stamp;

    #[test]
    fn seconds_become_a_date() {
        assert_eq!(Stamp::from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(Stamp::from_unix(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(Stamp::from_unix(1_767_225_599), "2025-12-31T23:59:59Z");
    }
}
