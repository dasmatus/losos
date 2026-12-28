//! The periods of a repeat (a day, a week, a month, a year) and the days a
//! rule picks in each.

use super::civil::Civil;
use super::rule::{Freq, Rule};
use alloc::vec;
use alloc::vec::Vec;

/// A rule's periods, counted from the one the event starts in.
#[derive(losos_fields::Fields)]
#[fields(get, new)]
pub(super) struct Periods<'a> {
    rule: &'a Rule,
    /// The day number the event starts on.
    start_day: i64,
}

impl Periods<'_> {
    /// The first day of the `k`-th period after the start's own.
    pub(super) fn first_day(&self, k: i64) -> i64 {
        let (year, month, _) = Civil::of_days(self.start_day).into_parts();
        match self.rule.freq() {
            Freq::Daily => self.start_day + k,
            Freq::Weekly => self.start_day - Civil::weekday(self.start_day) + 7 * k,
            Freq::Monthly => {
                let months = (year * 12 + (month - 1)) + k;
                Civil::new(months.div_euclid(12), months.rem_euclid(12) + 1, 1).days()
            }
            Freq::Yearly => Civil::new(year + k, 1, 1).days(),
        }
    }

    /// The longest a period can be, in days.
    pub(super) fn longest(&self) -> i64 {
        match self.rule.freq() {
            Freq::Daily => 1,
            Freq::Weekly => 7,
            Freq::Monthly => 31,
            Freq::Yearly => 366,
        }
    }

    /// The days the rule picks in the period that starts on `first`, in
    /// order.
    pub(super) fn days(&self, first: i64) -> Vec<i64> {
        let rule = self.rule;
        let (year, month, day) = Civil::of_days(first).into_parts();
        let mut days = match rule.freq() {
            Freq::Daily => {
                let len = Civil::new(year, month, day).month_len();
                let weekday_fits =
                    rule.by_day().is_empty() || rule.has_weekday(Civil::weekday(first));
                let date_fits = rule.by_month_day().is_empty()
                    || rule.by_month_day().contains(&day)
                    || rule.by_month_day().contains(&(day - len - 1));
                if weekday_fits && date_fits {
                    vec![first]
                } else {
                    vec![]
                }
            }
            Freq::Weekly if rule.by_day().is_empty() => {
                vec![first + Civil::weekday(self.start_day)]
            }
            Freq::Weekly => rule.by_day().iter().map(|(_, day)| first + day).collect(),
            Freq::Monthly => self.in_month(year, month),
            Freq::Yearly if rule.by_month().is_empty() => {
                self.in_month(year, Civil::of_days(self.start_day).month())
            }
            Freq::Yearly => rule
                .by_month()
                .iter()
                .flat_map(|month| self.in_month(year, *month))
                .collect(),
        };
        if !rule.by_month().is_empty() && rule.freq() != Freq::Yearly {
            days.retain(|day| rule.by_month().contains(&Civil::of_days(*day).month()));
        }
        days.sort_unstable();
        days.dedup();
        if !rule.by_set_pos().is_empty() {
            days = self.positions(&days);
        }
        days
    }

    /// The days the rule picks in one month.
    fn in_month(&self, year: i64, month: i64) -> Vec<i64> {
        let rule = self.rule;
        let first = Civil::new(year, month, 1);
        let (len, first) = (first.month_len(), first.days());
        let start = Civil::of_days(self.start_day).day();
        if !rule.by_month_day().is_empty() {
            rule.by_month_day()
                .iter()
                .map(|day| if *day < 0 { len + 1 + day } else { *day })
                .filter(|day| (1..=len).contains(day))
                .map(|day| first + day - 1)
                .filter(|day| rule.by_day().is_empty() || rule.has_weekday(Civil::weekday(*day)))
                .collect()
        } else if !rule.by_day().is_empty() {
            rule.by_day()
                .iter()
                .flat_map(|(ordinal, weekday)| {
                    let all: Vec<i64> = (first..first + len)
                        .filter(|day| Civil::weekday(*day) == *weekday)
                        .collect();
                    match *ordinal {
                        0 => all,
                        ordinal => Periods::nth(&all, ordinal).into_iter().collect(),
                    }
                })
                .collect()
        } else if start <= len {
            vec![first + start - 1]
        } else {
            Vec::new()
        }
    }

    /// The `n`-th of `days`, from 1, or from the end when it is negative.
    fn nth(days: &[i64], n: i64) -> Option<i64> {
        let at = if n > 0 {
            usize::try_from(n - 1).ok()?
        } else {
            days.len()
                .checked_sub(usize::try_from(n.unsigned_abs()).ok()?)?
        };
        days.get(at).copied()
    }

    /// `BYSETPOS`: the places it names among the period's `days`.
    fn positions(&self, days: &[i64]) -> Vec<i64> {
        let mut picked: Vec<i64> = self
            .rule
            .by_set_pos()
            .iter()
            .filter_map(|place| Periods::nth(days, *place))
            .collect();
        picked.sort_unstable();
        picked.dedup();
        picked
    }
}
