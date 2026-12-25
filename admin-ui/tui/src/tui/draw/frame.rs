//! The bars above and below the pane.

use super::super::app::{App, Focus};
use super::super::model::{Line, Span, Tone};
use super::{tone_colour, Painter};
use crate::i18n::t;
use crate::num::Cells;
use crate::theme::{LogoSize, C};
use ratatui::layout::Rect;

/// The bars above and below the pane.
pub(super) struct Frame;

impl Frame {
    pub(super) fn header(app: &App, painter: &mut Painter<'_>, area: Rect) {
        let (status, tone) = app.status();
        let (logo_w, _) = painter.logo(area.x + 1, area.y, LogoSize::Small);
        let lines: Vec<Vec<Span>> = vec![
            vec![
                Span::new("LosOS", C::Ink).bold(),
                Span::new(format!("  {}", app.host().kind().word()), C::Faint),
            ],
            vec![Span::new(app.title(), C::Ink).bold()],
            vec![Span::new(
                match app.who() {
                    Some(who) => format!("{}  {who}", app.host().url()),
                    None => app.host().url().clone(),
                },
                C::Muted,
            )],
            vec![
                Span::new("● ", tone_colour(tone)),
                Span::new(
                    status,
                    if tone == Tone::Muted {
                        C::Muted
                    } else {
                        C::Ink
                    },
                ),
            ],
            vec![],
        ];
        let x = area.x + 1 + logo_w;
        for (i, spans) in lines.into_iter().enumerate() {
            let mut all = vec![Span::raw("  ")];
            all.extend(spans);
            painter.line(
                x,
                area.y + i.cells(),
                area.width.saturating_sub(x - area.x),
                &Line::new(all, C::Ground),
            );
        }
    }

    pub(super) fn footer(app: &App, painter: &mut Painter<'_>, x: u16, y: u16, cols: u16) {
        let dirty = app.form().dirty() && app.form().rebuild().is_none();
        let keys: Vec<(&str, String)> = if app.filter().is_some() {
            vec![
                ("↑↓", t("tui.keys.move")),
                ("Enter", t("tui.keys.open")),
                ("Esc", t("tui.keys.clear")),
            ]
        } else {
            let mut keys = vec![
                ("↑↓ j k", t("tui.keys.move")),
                (
                    "Enter",
                    t(if app.focus() == Focus::Sidebar {
                        "tui.keys.open"
                    } else {
                        "tui.keys.change"
                    }),
                ),
                ("Tab", t("tui.keys.switch")),
                ("/", t("tui.keys.search")),
            ];
            if dirty {
                keys.push(("a", t("settings.applyBar.apply")));
                keys.push(("d", t("settings.applyBar.discard")));
            }
            keys.push(("r", t("tui.keys.refresh")));
            keys.push(("?", t("tui.keys.help")));
            keys.push(("q", t("tui.keys.quit")));
            keys
        };
        let mut spans = vec![Span::raw(" ")];
        for (k, what) in keys {
            spans.push(Span::new(format!(" {k} "), C::Ink).on(C::Sunk).bold());
            spans.push(Span::new(format!(" {what}  "), C::Muted));
        }
        painter.line(x, y, cols, &Line::new(spans, C::Ground));
    }
}
