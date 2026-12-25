//! What a calendar-query looks for: a component, and a stretch of time.

use crate::xml::{Element, Namespace};
use alloc::string::String;

/// `<cal:comp-filter>` and `<cal:time-range>` of a calendar-query: the
/// component asked for and the window, if any.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Window {
    pub component: Option<String>,
    pub start: Option<i64>,
    pub end: Option<i64>,
}

impl Window {
    /// The filter of a calendar-query's root; `time` reads an iCalendar
    /// moment as seconds.
    #[must_use]
    pub fn read(root: &Element, time: impl Fn(&str) -> Option<i64>) -> Window {
        let caldav = Namespace::Caldav.uri();
        let inner = root
            .find(&[(caldav, "filter"), (caldav, "comp-filter")])
            .and_then(|calendar| calendar.child(caldav, "comp-filter"));
        let Some(inner) = inner else {
            return Window::default();
        };
        let range = inner.child(caldav, "time-range");
        let moment = |key: &str| range?.attr(key).and_then(&time);
        Window {
            component: inner.attr("name").map(str::to_ascii_uppercase),
            start: moment("start"),
            end: moment("end"),
        }
    }

    /// Whether an object of this component, from `first` to `last`, is
    /// one the query looks for.
    #[must_use]
    pub fn takes(&self, component: Option<&str>, first: Option<i64>, last: Option<i64>) -> bool {
        let wanted = self.component.as_deref();
        (wanted.is_none() || component == wanted) && self.covers(first, last)
    }

    /// Does an object fall in `[start, end)`? Without a start it is
    /// unbounded (a task with no dates, a repeating event) and always does.
    #[must_use]
    pub fn covers(&self, first: Option<i64>, last: Option<i64>) -> bool {
        let Some(first) = first else {
            return true;
        };
        let last = last.unwrap_or(i64::MAX);
        let before_end = self.end.is_none_or(|end| first < end);
        let after_start = self
            .start
            .is_none_or(|start| last > start || (last == first && first >= start));
        before_end && after_start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_range_keeps_what_overlaps() {
        let covers = |first, last, start, end| {
            Window {
                component: None,
                start: Some(start),
                end: Some(end),
            }
            .covers(first, last)
        };
        assert!(covers(Some(10), Some(20), 15, 30));
        assert!(!covers(Some(10), Some(20), 20, 30));
        assert!(!covers(Some(30), Some(40), 0, 30));
        assert!(covers(Some(10), None, 1000, 2000));
        assert!(covers(None, None, 1000, 2000));
        assert!(covers(Some(20), Some(20), 20, 30));
    }

    #[test]
    fn a_component_is_the_one_asked_for_or_any() {
        let tasks = Window {
            component: Some("VTODO".into()),
            ..Window::default()
        };
        assert!(tasks.takes(Some("VTODO"), None, None));
        assert!(!tasks.takes(Some("VEVENT"), None, None));
        assert!(!tasks.takes(None, None, None));
        assert!(Window::default().takes(None, None, None));
    }
}
