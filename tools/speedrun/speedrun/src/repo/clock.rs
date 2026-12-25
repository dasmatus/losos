//! Wall-clock seconds and how log prints them.

use std::time::{SystemTime, UNIX_EPOCH};

/// A moment as whole seconds since the Unix epoch.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), get, edit, new)]
pub(crate) struct UnixSecs(i64);

impl UnixSecs {
    /// Now, or `SPEEDRUN_TIME` when it is set (tests pin the clock).
    pub(crate) fn now() -> Self {
        if let Ok(v) = std::env::var("SPEEDRUN_TIME") {
            if let Ok(n) = v.trim().parse::<i64>() {
                return Self(n);
            }
        }
        Self(i64::try_from(SystemTime::now().epoch_secs()).unwrap_or(i64::MAX))
    }

    /// `YYYY-MM-DD HH:MM:SS` in UTC.
    pub(crate) fn format(self) -> String {
        let tod = self.0.rem_euclid(86_400);
        let (y, m, d) = self.civil_date();
        format!(
            "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}",
            tod / 3600,
            (tod % 3600) / 60,
            tod % 60
        )
    }

    /// Year, month and day of this moment (Hinnant's civil-from-days).
    fn civil_date(self) -> (i64, u8, u8) {
        let days = self.0.div_euclid(86_400) + 719_468;
        let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
        let day_of_era = days - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let year = year_of_era + era * 400;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_index = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_index + 2) / 5 + 1;
        let month = if month_index < 10 {
            month_index + 3
        } else {
            month_index - 9
        };
        let year = if month <= 2 { year + 1 } else { year };
        // Day 1..=31 and month 1..=12 always fit a byte.
        let narrow = |n: i64| u8::try_from(n).unwrap_or_default();
        (year, narrow(month), narrow(day))
    }
}

/// A `SystemTime` as a count since the Unix epoch (0 before it).
pub(crate) trait EpochTime {
    fn epoch_secs(&self) -> u64;
    fn epoch_millis(&self) -> u128;
    fn epoch_nanos(&self) -> u128;
}

impl EpochTime for SystemTime {
    fn epoch_secs(&self) -> u64 {
        self.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
    }

    fn epoch_millis(&self) -> u128 {
        self.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis())
    }

    fn epoch_nanos(&self) -> u128 {
        self.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos())
    }
}
