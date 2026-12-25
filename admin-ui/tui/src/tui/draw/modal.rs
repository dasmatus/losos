//! A modal over the pane: the help, a busy line, a confirmation, or a
//! field being edited.

use super::super::app::Modal;
use super::super::model::{width, wrap, EditTarget, Line, Span};
use super::Painter;
use crate::i18n::t;
use crate::num::Cells;
use crate::theme::C;

/// What a modal shows: lines, then the field being edited, then more lines.
type Card = (Vec<Line>, Option<(String, bool)>, Vec<Line>);

impl Painter<'_> {
    /// A line of the modal's card.
    fn card(spans: Vec<Span>) -> Line {
        let mut all = vec![Span::raw("  ")];
        all.extend(spans);
        Line::new(all, C::Surface)
    }

    /// `modal` on a card centred in `cols` from `x`, starting below `top`.
    pub(super) fn modal(&mut self, modal: &Modal, x: u16, top: u16, cols: u16) {
        let w = cols.saturating_sub(4).min(70);
        let pad = (cols - w) / 2;
        let (lines, field, after) = Self::modal_lines(modal, w);
        let mut y = top + 1;
        for line in &lines {
            self.line(x + pad, y, w, line);
            y += 1;
        }
        if let Some((value, masked)) = field {
            let shown = if masked {
                "•".repeat(value.chars().count())
            } else {
                value
            };
            let fill = 40usize.saturating_sub(width(&shown)).max(1);
            self.line(x + pad, y, 2, &Painter::card(vec![]));
            let field_w = (width(&shown) + 2 + fill).cells();
            self.line(
                x + pad + 2,
                y,
                field_w.min(w.saturating_sub(2)),
                &Line::new(
                    vec![
                        Span::new(format!(" {shown}"), C::Ink),
                        Span::new("▏", C::Accent),
                        Span::raw(" ".repeat(fill)),
                    ],
                    C::Sunk,
                ),
            );
            y += 1;
        }
        for line in &after {
            self.line(x + pad, y, w, line);
            y += 1;
        }
    }

    fn modal_lines(modal: &Modal, width: u16) -> Card {
        let mut lines: Vec<Line> = Vec::new();
        let mut field: Option<(String, bool)> = None;
        let mut after: Vec<Line> = Vec::new();
        match modal {
            Modal::Help => {
                lines.push(Painter::card(vec![
                    Span::new(t("tui.help.title"), C::Ink).bold()
                ]));
                lines.push(Painter::card(vec![]));
                for (k, what) in [
                    ("↑ ↓  j k", "tui.help.move"),
                    ("Enter  Space", "tui.help.enter"),
                    ("Tab", "tui.help.tab"),
                    ("← h  Esc", "tui.help.back"),
                    ("/", "tui.help.search"),
                    ("a  d", "tui.help.apply"),
                    ("r", "tui.help.refresh"),
                    ("PgUp PgDn", "tui.help.page"),
                    ("q  Ctrl-C", "tui.help.quit"),
                ] {
                    lines.push(Painter::card(vec![
                        Span::new(format!("{k:<14}"), C::Accent).bold(),
                        Span::new(t(what), C::Muted),
                    ]));
                }
                lines.push(Painter::card(vec![]));
                lines.push(Painter::card(vec![Span::new(
                    t("tui.help.close"),
                    C::Faint,
                )]));
            }
            Modal::Busy(text) => lines.push(Painter::card(vec![Span::new(
                format!("◐ {text}"),
                C::Accent,
            )])),
            Modal::Confirm { spec, .. } => {
                lines.push(Painter::card(vec![
                    Span::new(spec.title().clone(), C::Ink).bold()
                ]));
                lines.push(Painter::card(vec![]));
                for paragraph in spec.body() {
                    for text in wrap(paragraph, width.saturating_sub(4) as usize) {
                        lines.push(Painter::card(vec![Span::new(text, C::Muted)]));
                    }
                    lines.push(Painter::card(vec![]));
                }
                lines.push(Painter::card(vec![
                    Span::new(" Enter ", C::Ground).on(C::Accent).bold(),
                    Span::new(format!(" {}    ", spec.confirm()), C::Ink),
                    Span::new(" Esc ", C::Ink).on(C::Sunk).bold(),
                    Span::new(format!(" {}", spec.cancel()), C::Muted),
                ]));
            }
            Modal::Edit {
                prompt,
                masked,
                value,
                target,
            } => {
                for text in wrap(prompt, width.saturating_sub(4) as usize) {
                    lines.push(Painter::card(vec![Span::new(text, C::Ink).bold()]));
                }
                lines.push(Painter::card(vec![]));
                field = Some((value.clone(), *masked));
                after.push(Painter::card(vec![]));
                let hint = t(match target {
                    _ if *masked => "tui.edit.hintMasked",
                    EditTarget::AddDisk(_) => "tui.edit.hintDisk",
                    _ => "tui.edit.hint",
                });
                for text in wrap(&hint, width.saturating_sub(4) as usize) {
                    after.push(Painter::card(vec![Span::new(text, C::Faint)]));
                }
            }
        }
        (lines, field, after)
    }
}
