//! The hours a box lends its processor, drawn.

use super::super::model::Span;
use super::{minutes_of, spans_of};
use crate::i18n::t;
use crate::theme::C;
use crate::tr;

/// The hours a box lends its processor, drawn.
pub struct Hours;

impl Hours {
    #[must_use]
    pub fn describe_window(start_hhmm: &str, end_hhmm: &str) -> String {
        let (Some(start), Some(end)) = (minutes_of(start_hhmm), minutes_of(end_hhmm)) else {
            return t("settings.window.notSet");
        };
        if start == end {
            return t("settings.window.nothing");
        }
        let total: u32 = spans_of(start, end).iter().map(|(f, to)| to - f).sum();
        let length = if total.is_multiple_of(60) && total >= 60 {
            tr!("settings.format.hours", count = total / 60)
        } else {
            tr!("settings.format.minutes", count = total)
        };
        let key = if start > end {
            "settings.window.sharedWraps"
        } else {
            "settings.window.shared"
        };
        tr!(key, start = start_hhmm, end = end_hhmm, length = length)
    }

    /// The 24-hour strip, one cell per hour, lent hours in the accent.
    pub(super) fn hour_strip(start_hhmm: &str, end_hhmm: &str, muted: bool) -> Vec<Vec<Span>> {
        let spans = match (minutes_of(start_hhmm), minutes_of(end_hhmm)) {
            (Some(s), Some(e)) => spans_of(s, e),
            _ => vec![],
        };
        let mut cells = Vec::new();
        let mut labels = Vec::new();
        for hour in 0..24u32 {
            let (h0, h1) = (hour * 60, hour * 60 + 60);
            let covered: u32 = spans
                .iter()
                .map(|(f, to)| (*to).min(h1).saturating_sub((*f).max(h0)))
                .sum();
            let colour = if muted { C::Faint } else { C::Accent };
            cells.push(match covered {
                0 => Span::new("░░ ", C::Line),
                1..=59 => Span::new("▒▒ ", colour),
                _ => Span::new("██ ", colour),
            });
            labels.push(Span::new(
                if hour % 3 == 0 {
                    format!("{hour:02} ")
                } else {
                    "   ".into()
                },
                C::Faint,
            ));
        }
        vec![cells, labels]
    }
}
