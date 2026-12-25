//! The rows under the pane: the pane's own lines with the scroll mark, the
//! notice, and the Apply bar.

use super::super::app::App;
use super::super::model::{Line, Span, Tone};
use super::Painter;
use crate::i18n::t;
use crate::theme::C;
use crate::tr;

impl Painter<'_> {
    /// The laid-out pane from `app.scroll`, with ↓ when there is more.
    pub(super) fn pane_body(
        &mut self,
        app: &App,
        px: u16,
        top: u16,
        pane_cols: u16,
        body_rows: u16,
    ) {
        let (lines, _) = app.laid();
        let more = lines.len() > app.scroll() + body_rows as usize;
        for i in 0..body_rows {
            let mut line = lines
                .get(app.scroll() + i as usize)
                .cloned()
                .unwrap_or_else(Line::blank);
            line.spans_mut().insert(0, Span::raw(" ").on(C::Ground));
            self.line(px, top + i, pane_cols.saturating_sub(1), &line);
            let mark = if i + 1 == body_rows && more {
                "↓"
            } else {
                " "
            };
            self.line(
                px + pane_cols.saturating_sub(1),
                top + i,
                1,
                &Line::new(vec![Span::new(mark, C::Faint)], C::Ground),
            );
        }
    }

    /// The notice row, if there is one; the rows it took.
    pub(super) fn notice_bar(&mut self, app: &App, x: u16, y: u16, cols: u16) -> u16 {
        let Some((notice, _)) = app.notice() else {
            return 0;
        };
        let text = if notice.text().is_empty() {
            notice.title().clone()
        } else {
            format!("{}: {}", notice.title(), notice.text())
        };
        let tone = match notice.tone() {
            Tone::Ok => C::Ok,
            Tone::Crit => C::Crit,
            _ => C::Accent,
        };
        self.line(
            x,
            y,
            cols,
            &Line::new(
                vec![Span::new(" ● ", tone), Span::new(text, C::Ink)],
                C::Sunk,
            ),
        );
        1
    }

    /// The two rows of the rebuild or the pending change.
    pub(super) fn apply_bar(&mut self, app: &App, x: u16, y: u16, cols: u16) {
        let (first, second) = if let Some(r) = app.form().rebuild() {
            (
                vec![
                    Span::new(" ◐ ", C::Accent).bold(),
                    Span::new(r.title().clone(), C::Ink).bold(),
                ],
                vec![Span::new(format!("   {}", r.message()), C::Muted)],
            )
        } else {
            let valid = app.form().valid();
            (
                vec![
                    Span::new(" ● ", C::Accent),
                    Span::new(
                        tr!(
                            "settings.applyBar.pending",
                            count = app.form().change_count()
                        ),
                        C::Ink,
                    )
                    .bold(),
                ],
                vec![Span::new(
                    format!(
                        "   {}",
                        t(if valid {
                            "settings.applyBar.valid"
                        } else {
                            "settings.applyBar.invalid"
                        })
                    ),
                    if valid { C::Muted } else { C::Crit },
                )],
            )
        };
        self.line(x, y, cols, &Line::new(first, C::Surface));
        self.line(x, y + 1, cols, &Line::new(second, C::Surface));
    }
}
