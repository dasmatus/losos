//! An RRULE's value read and written.

use super::rule::{Freq, Rule};
use super::time::Time;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write as _;

impl Freq {
    fn parse(name: &str) -> Option<Freq> {
        match name.trim().to_ascii_uppercase().as_str() {
            "DAILY" => Some(Freq::Daily),
            "WEEKLY" => Some(Freq::Weekly),
            "MONTHLY" => Some(Freq::Monthly),
            "YEARLY" => Some(Freq::Yearly),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Freq::Daily => "DAILY",
            Freq::Weekly => "WEEKLY",
            Freq::Monthly => "MONTHLY",
            Freq::Yearly => "YEARLY",
        }
    }
}

impl Rule {
    /// `None` for what this module cannot expand (hourly and finer); the
    /// event then shows once, at its start.
    pub(super) fn parse(value: &str) -> Option<Rule> {
        let mut rule = Rule::build()
            .freq(Freq::Daily)
            .interval(1)
            .count(None)
            .until(None)
            .by_day(Vec::new())
            .by_month_day(Vec::new())
            .by_month(Vec::new())
            .by_set_pos(Vec::new())
            .done();
        let mut freq = None;
        for part in value.split(';') {
            let Some((key, value)) = part.split_once('=') else {
                continue;
            };
            let positive = || value.trim().parse::<i64>().ok().filter(|n| *n >= 1);
            match key.trim().to_ascii_uppercase().as_str() {
                "FREQ" => freq = Some(Freq::parse(value)?),
                "INTERVAL" => rule.set_interval(positive()?),
                "COUNT" => rule.set_count(Some(positive()?)),
                "UNTIL" => rule.set_until(Time::read(value, &[])),
                "BYDAY" => {
                    for day in Rule::list(value).take(31) {
                        rule.by_day_mut().push(Rule::ordinal_day(day)?);
                    }
                }
                "BYMONTHDAY" => {
                    rule.set_by_month_day(Rule::numbers(value, 31, |day| {
                        day != 0 && (-31..=31).contains(&day)
                    }));
                }
                "BYMONTH" => {
                    rule.set_by_month(Rule::numbers(value, 12, |month| (1..=12).contains(&month)));
                }
                "BYSETPOS" => {
                    rule.set_by_set_pos(Rule::numbers(value, 31, |at| {
                        at != 0 && (-366..=366).contains(&at)
                    }));
                }
                _ => {}
            }
        }
        rule.set_freq(freq?);
        Some(rule)
    }

    fn list(value: &str) -> impl Iterator<Item = &str> {
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
    }

    /// The numbers among the first `most` entries that `fits` takes.
    fn numbers(value: &str, most: usize, fits: impl Fn(i64) -> bool) -> Vec<i64> {
        Rule::list(value)
            .take(most)
            .filter_map(|item| item.parse().ok())
            .filter(|number| fits(*number))
            .collect()
    }

    /// `2TU` or `-1FR` or `MO`, as (ordinal, weekday).
    fn ordinal_day(day: &str) -> Option<(i64, i64)> {
        let (ordinal, name) = day.split_at_checked(day.len().saturating_sub(2))?;
        let weekday = Rule::day_number(name)?;
        if ordinal.is_empty() {
            return Some((0, weekday));
        }
        Some((ordinal.trim_start_matches('+').parse().ok()?, weekday))
    }

    /// The RRULE value again.
    pub(super) fn text(&self) -> String {
        let mut out = format!("FREQ={}", self.freq().name());
        if self.interval() > 1 {
            let _ = write!(out, ";INTERVAL={}", self.interval());
        }
        if let Some(count) = self.count() {
            let _ = write!(out, ";COUNT={count}");
        }
        if let Some(until) = self.until() {
            let _ = write!(out, ";UNTIL={}", until.value());
        }
        if !self.by_day().is_empty() {
            let days: Vec<String> = self
                .by_day()
                .iter()
                .map(|(ordinal, day)| match (ordinal, Rule::day_name(*day)) {
                    (0, name) => name.to_owned(),
                    (ordinal, name) => format!("{ordinal}{name}"),
                })
                .collect();
            let _ = write!(out, ";BYDAY={}", days.join(","));
        }
        for (key, numbers) in [
            ("BYMONTHDAY", self.by_month_day()),
            ("BYMONTH", self.by_month()),
            ("BYSETPOS", self.by_set_pos()),
        ] {
            if !numbers.is_empty() {
                let numbers: Vec<String> = numbers.iter().map(ToString::to_string).collect();
                let _ = write!(out, ";{key}={}", numbers.join(","));
            }
        }
        out
    }
}
