//! An event's occurrences in a window of time.

use super::bound::Bound;
use super::event::Event;
use super::period::Periods;
use super::rule::Rule;
use super::time::Time;
use super::zone::Zone;
use alloc::vec::Vec;

/// What occurrences are asked for, in wall clock.
struct Window<'a> {
    from: i64,
    to: i64,
    /// Instances left to events of their own.
    skip: &'a [i64],
    limit: usize,
}

impl Rule {
    /// Whether a candidate start is past the rule's UNTIL.
    fn past_until(&self, start: &Time, at: i64) -> bool {
        let Some(until) = self.until() else {
            return false;
        };
        match (start.zone(), until.zone()) {
            // A date against a date, or a wall clock against a UTC moment
            // with no zone rules to turn one into the other: by the day.
            // UNTIL is the last instance's start or the end of the last day,
            // which for Europe and Africa falls on that day in UTC too.
            (Zone::Date, _) | (_, Zone::Date) | (Zone::Tz(_) | Zone::Floating, Zone::Utc) => {
                at.div_euclid(86_400) > until.day()
            }
            _ => at > until.at(),
        }
    }
}

impl Event {
    /// The starts (wall clock, as [`Time::at`]) of the occurrences that
    /// overlap `[from, to)`, also in wall clock; at most `limit`.
    /// Overridden instances (`skip`) and EXDATEs are left out.
    #[must_use]
    pub fn starts(&self, from: i64, to: i64, skip: &[i64], limit: usize) -> Vec<i64> {
        let window = Window {
            from,
            to,
            skip,
            limit,
        };
        let mut out = match self.rule() {
            Some(rule) => self.repeated(rule, &window),
            None => self.once(&window),
        };
        out.sort_unstable();
        out
    }

    fn once(&self, window: &Window<'_>) -> Vec<i64> {
        let mut out = Vec::new();
        if self.shows(self.start().at(), window) {
            out.push(self.start().at());
        }
        for extra in self.rdates() {
            if out.len() < window.limit
                && extra.at() != self.start().at()
                && self.shows(extra.at(), window)
            {
                out.push(extra.at());
            }
        }
        out
    }

    fn repeated(&self, rule: &Rule, window: &Window<'_>) -> Vec<i64> {
        let periods = Periods::new(rule, self.start().day());
        let mut out = self.walk(&periods, window);
        // The first instance is DTSTART even where the rule would not land
        // on it (RFC 5545 counts it either way).
        if !out.contains(&self.start().at())
            && self.shows(self.start().at(), window)
            && !periods
                .days(periods.first_day(0))
                .contains(&periods.start_day())
        {
            out.push(self.start().at());
        }
        for extra in self.rdates() {
            if out.len() < window.limit
                && !out.contains(&extra.at())
                && self.shows(extra.at(), window)
            {
                out.push(extra.at());
            }
        }
        out
    }

    /// The occurrences the rule itself makes.
    fn walk(&self, periods: &Periods<'_>, window: &Window<'_>) -> Vec<i64> {
        let rule = periods.rule();
        let mut out = Vec::new();
        let clock = self.start().at().rem_euclid(86_400);
        let step = rule.interval().max(1);
        let mut counted = 0i64;
        let mut period = 0i64;
        // Jump close to the window when nothing counts occurrences: a weekly
        // event from 2015 should not walk ten years of weeks first.
        if rule.count().is_none() && window.from - Bound::ZoneSlack.seconds() > self.start().at() {
            let gap_days = (window.from - self.start().at()) / 86_400;
            // By the longest a period can be, so the jump never lands past it.
            period = (gap_days / (periods.longest() * step) - 1).max(0) * step;
        }
        for _ in 0..Bound::Steps.count() {
            let first = periods.first_day(period);
            period += step;
            if first * 86_400 > window.to + 366 * 86_400 {
                break;
            }
            for day in periods.days(first) {
                let at = day * 86_400 + clock;
                if at < self.start().at() {
                    continue;
                }
                let over = rule.past_until(self.start(), at)
                    || rule.count().is_some_and(|count| counted >= count)
                    || at >= window.to;
                if over {
                    return out;
                }
                counted += 1;
                if self.shows(at, window) {
                    out.push(at);
                    if out.len() >= window.limit {
                        return out;
                    }
                }
            }
        }
        out
    }

    /// Whether an occurrence at `at` is in the window and not left out.
    fn shows(&self, at: i64, window: &Window<'_>) -> bool {
        let len = self.length().max(0);
        let overlaps =
            at < window.to && (at + len > window.from || (len == 0 && at >= window.from));
        overlaps && !window.skip.contains(&at) && !self.is_excluded(at)
    }

    fn is_excluded(&self, at: i64) -> bool {
        self.exdates().iter().any(|left_out| {
            if left_out.is_date() || self.start().is_date() {
                left_out.day() == at.div_euclid(86_400)
            } else {
                left_out.at() == at
            }
        })
    }
}
