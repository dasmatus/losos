//! How an event repeats (`RRULE`), the parts of it that are expanded.

use super::time::Time;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// How often an event repeats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Freq {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// An RRULE, the parts of it this module expands.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(interval, count, until, by_day, by_month_day, by_month, by_set_pos),
    copy(freq),
    set(freq, interval, count, until, by_month_day, by_month, by_set_pos),
    edit(by_day),
    build
)]
pub struct Rule {
    freq: Freq,
    interval: i64,
    count: Option<i64>,
    until: Option<Time>,
    /// (ordinal, weekday): ordinal 0 for every one, 1 the first, -1 the
    /// last; Monday 0.
    by_day: Vec<(i64, i64)>,
    by_month_day: Vec<i64>,
    by_month: Vec<i64>,
    by_set_pos: Vec<i64>,
}

impl Rule {
    /// The day of a weekday number as an RRULE names it.
    pub(super) fn day_name(day: i64) -> &'static str {
        match day {
            0 => "MO",
            1 => "TU",
            2 => "WE",
            3 => "TH",
            4 => "FR",
            5 => "SA",
            _ => "SU",
        }
    }

    /// The weekday number of `MO`, `TU`, …, whatever its case.
    pub(super) fn day_number(name: &str) -> Option<i64> {
        (0..7).find(|day| Rule::day_name(*day).eq_ignore_ascii_case(name))
    }

    /// Whether the weekday of the day number `day` is one of the rule's.
    pub(super) fn has_weekday(&self, weekday: i64) -> bool {
        self.by_day.iter().any(|(_, wanted)| *wanted == weekday)
    }
}
