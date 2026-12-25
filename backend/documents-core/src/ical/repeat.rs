//! How an event repeats, as the page sets it.

use super::rule::{Freq, Rule};
use super::time::Time;
use super::zone::Zone;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// How an event repeats, as the page sets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Repeat {
    pub freq: Freq,
    #[serde(default = "Repeat::every")]
    pub interval: i64,
    /// The last day, `2026-12-31`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// `MO`, `TU`, …: the days of the week, for a weekly repeat.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<String>,
    /// The event's zone's offset from UTC on the last day, in minutes
    /// east, which the page knows and the box does not: UNTIL is UTC.
    #[serde(default, skip_serializing)]
    pub offset: i64,
}

impl Repeat {
    /// The interval of a repeat that names none.
    fn every() -> i64 {
        1
    }

    /// The repeat of a rule, where the page's fields can say it.
    #[must_use]
    pub fn of(rule: &Rule) -> Option<Repeat> {
        let plain_days = rule.by_day.iter().all(|(ordinal, _)| *ordinal == 0);
        if !rule.by_month_day.is_empty()
            || !rule.by_month.is_empty()
            || !rule.by_set_pos.is_empty()
            || !plain_days
            || (rule.freq != Freq::Weekly && !rule.by_day.is_empty())
        {
            return None;
        }
        Some(Repeat {
            freq: rule.freq,
            interval: rule.interval,
            until: rule.until.as_ref().map(|until| {
                Time {
                    at: until.at,
                    zone: Zone::Date,
                }
                .local()
            }),
            count: rule.count,
            days: rule
                .by_day
                .iter()
                .map(|(_, day)| Rule::day_name(*day).to_owned())
                .collect(),
            offset: 0,
        })
    }

    /// The end of the last day, in the start's own terms.
    fn until(&self, start: &Time) -> Result<Option<Time>, String> {
        let Some(last) = self.until.as_deref().filter(|day| !day.is_empty()) else {
            return Ok(None);
        };
        let day = Time::from_page(last, None)
            .filter(Time::is_date)
            .ok_or("the repeat's last day is not a date")?;
        let end = day.at + 86_399;
        Ok(Some(match &start.zone {
            Zone::Date => day,
            Zone::Utc | Zone::Floating => Time {
                at: end,
                zone: start.zone.clone(),
            },
            // A zoned wall clock's UNTIL is UTC (RFC 5545): the end of the
            // last day there, kept on that day in UTC too, which is how it
            // is read back (`Rule::past_until`).
            Zone::Tz(_) => Time {
                at: end - self.offset.clamp(0, 14 * 60) * 60,
                zone: Zone::Utc,
            },
        }))
    }

    /// The rule this makes for an event that starts at `start`.
    pub(super) fn rule(&self, start: &Time) -> Result<Rule, String> {
        if !(1..=1000).contains(&self.interval) {
            return Err("the repeat's interval is out of range".into());
        }
        let until = self.until(start)?;
        let mut by_day = self
            .days
            .iter()
            .map(|day| Rule::day_number(day).map(|number| (0, number)))
            .collect::<Option<Vec<_>>>()
            .ok_or("a repeat day is not a day of the week")?;
        if self.freq != Freq::Weekly {
            by_day.clear();
        }
        Ok(Rule {
            freq: self.freq,
            interval: self.interval,
            count: self.count.filter(|count| (1..=10_000).contains(count)),
            until,
            by_day,
            by_month_day: Vec::new(),
            by_month: Vec::new(),
            by_set_pos: Vec::new(),
        })
    }
}
