//! A pane laid out: its models turned into the lines the shell draws.

use super::{control_spans, width, wrap, Line, PaneModel, Row, Span};
use crate::theme::C;

impl Row {
    /// This row's lines at `inner` wide: the title with its control, the
    /// detail, and any extra lines, all carrying the row's number.
    fn lay_out(&self, selected: bool, index: usize, inner: usize, lines: &mut Vec<Line>) {
        let bg = if selected { C::AccentWash } else { C::Surface };
        let control = control_spans(self);
        let control_width: usize = control.iter().map(|s| width(&s.text)).sum();
        let title_room = inner.saturating_sub(control_width + 2).max(8);
        let marker = Span::new(if selected { "› " } else { "  " }, C::Accent).bold();
        let title_colour = if selected { C::Accent } else { C::Ink };
        for (n, text) in wrap(&self.title, title_room).into_iter().enumerate() {
            let gap = inner.saturating_sub(width(&text) + control_width).max(1);
            let mut title = Span::new(text, title_colour);
            title.bold = selected;
            let mut spans = vec![
                if n == 0 {
                    marker.clone()
                } else {
                    Span::raw("  ")
                },
                title,
            ];
            if n == 0 && control_width > 0 {
                spans.push(Span::raw(" ".repeat(gap)));
                spans.extend(control.iter().cloned());
            }
            lines.push(Line {
                spans,
                bg,
                row: Some(index),
            });
        }
        if let Some(detail) = &self.detail {
            for text in wrap(detail, inner) {
                lines.push(Line {
                    spans: vec![Span::raw("  "), Span::new(text, C::Muted)],
                    bg,
                    row: Some(index),
                });
            }
        }
        for extra in &self.extra {
            let mut spans = vec![Span::raw("  ")];
            spans.extend(extra.iter().cloned());
            lines.push(Line {
                spans,
                bg,
                row: Some(index),
            });
        }
    }
}

impl PaneModel {
    /// Lay a pane out at `cols` wide. Rows are numbered in order across
    /// sections; that number is what the shell's cursor holds.
    #[must_use]
    pub fn layout(&self, cols: usize, cursor: Option<usize>) -> (Vec<Line>, usize) {
        let mut lines = Vec::new();
        let inner = cols.saturating_sub(4).max(20);

        lines.push(Line::new(
            vec![Span::new(self.title.clone(), C::Ink).bold()],
            C::Ground,
        ));
        if let Some(summary) = &self.summary {
            for text in wrap(summary, cols) {
                lines.push(Line::new(vec![Span::new(text, C::Muted)], C::Ground));
            }
        }

        let mut index = 0;
        for section in &self.sections {
            lines.push(Line::blank());
            if let Some(title) = &section.title {
                lines.push(Line::new(
                    vec![Span::new(title.clone(), C::Muted).bold()],
                    C::Ground,
                ));
            }
            if let Some(notice) = &section.notice {
                let colour = notice.tone.colour();
                if let Some(title) = &notice.title {
                    lines.push(Line::new(
                        vec![
                            Span::new("▌ ", colour),
                            Span::new(title.clone(), C::Ink).bold(),
                        ],
                        C::Sunk,
                    ));
                }
                for text in wrap(&notice.text, cols.saturating_sub(2)) {
                    lines.push(Line::new(
                        vec![Span::new("▌ ", colour), Span::new(text, C::Muted)],
                        C::Sunk,
                    ));
                }
                if !section.rows.is_empty() || !section.lines.is_empty() {
                    lines.push(Line::blank());
                }
            }
            for spans in &section.lines {
                lines.push(Line::new(spans.clone(), C::Surface));
            }
            for (i, row) in section.rows.iter().enumerate() {
                let selected = cursor == Some(index);
                row.lay_out(selected, index, inner, &mut lines);
                if i + 1 < section.rows.len() {
                    lines.push(Line::new(
                        vec![Span::raw("  "), Span::new("─".repeat(inner), C::Hair)],
                        C::Surface,
                    ));
                }
                index += 1;
            }
            if let Some(caption) = &section.caption {
                for text in wrap(caption, cols) {
                    lines.push(Line::new(vec![Span::new(text, C::Faint)], C::Ground));
                }
            }
        }
        (lines, index)
    }
}
