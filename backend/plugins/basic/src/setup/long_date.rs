//! A day written out, as the script page's `toLocaleDateString` with
//! `dateStyle: "long"` writes it (en-GB, sk-SK, de-DE).

use alloc::{format, string::String};
use losos_page::i18n::Locale;

pub(crate) struct LongDate {
    year: i64,
    month: usize,
    day: i64,
}

impl LongDate {
    /// The day of a Unix time, in UTC.
    pub(crate) fn of_seconds(now: u64) -> LongDate {
        // Howard Hinnant's civil_from_days, for days after 1970.
        let days = i64::try_from(now / 86_400).unwrap_or_default() + 719_468;
        let era = days / 146_097;
        let day_of_era = days % 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * day_of_year + 2) / 153;
        let month = if shifted < 10 {
            shifted + 3
        } else {
            shifted - 9
        };
        LongDate {
            year: year_of_era + era * 400 + i64::from(month <= 2),
            month: usize::try_from(month).unwrap_or(1),
            day: day_of_year - (153 * shifted + 2) / 5 + 1,
        }
    }

    /// The day of an RFC 3339 time.
    pub(crate) fn of_iso(text: &str) -> Option<LongDate> {
        let mut parts = text.get(..10)?.split('-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        ((1..=12).contains(&month) && (1..=31).contains(&day)).then_some(LongDate {
            year,
            month,
            day,
        })
    }

    pub(crate) fn text(&self, locale: Locale) -> String {
        let (names, dot) = match locale {
            Locale::En => ("January February March April May June July August September October November December", ""),
            Locale::Sk => ("januára februára marca apríla mája júna júla augusta septembra októbra novembra decembra", "."),
            Locale::De => ("Januar Februar März April Mai Juni Juli August September Oktober November Dezember", "."),
        };
        let name = names.split(' ').nth(self.month - 1).unwrap_or_default();
        format!("{}{dot} {name} {}", self.day, self.year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_in_each_language() {
        let day = LongDate::of_seconds(1_798_012_800);
        assert_eq!(day.text(Locale::En), "23 December 2026");
        assert_eq!(day.text(Locale::Sk), "23. decembra 2026");
        let leap = LongDate::of_seconds(1_835_395_200);
        assert_eq!(leap.text(Locale::De), "29. Februar 2028");
        let iso = LongDate::of_iso("2027-03-01T00:00:00Z").expect("a day");
        assert_eq!(iso.text(Locale::De), "1. März 2027");
        assert!(LongDate::of_iso("soon").is_none());
    }
}
