//! Drawing the shell into a ratatui buffer: every line is laid out by the
//! model first, so drawing is painting spans onto their backgrounds.

use frame::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use super::app::{App, Focus};
use super::model::{clip, Line, Span, Tone};
use crate::i18n::t;
use crate::num::Cells;
use crate::theme::{logo_cells, LogoSize, Theme, C};

pub const SIDEBAR: u16 = 26;
pub const HEADER: u16 = 5;

mod bars;
mod frame;
mod modal;

/// Paints lines with the theme.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Painter<'a> {
    buf: &'a mut Buffer,
    theme: Theme,
}

impl Painter<'_> {
    fn style(&self, span: &Span, bg: C) -> Style {
        let mut style = Style::default().bg(self.theme.c(span.bg().unwrap_or(bg)));
        if let Some(c) = span.color() {
            style = style.fg(self.theme.c(c));
        }
        if span.is_bold() {
            style = style.add_modifier(Modifier::BOLD);
        }
        style
    }

    /// One laid-out line at (x, y), padded to `w` with its background.
    pub fn line(&mut self, x: u16, y: u16, w: u16, line: &Line) {
        let area = *self.buf.area();
        if y >= area.bottom() || x >= area.right() {
            return;
        }
        let w = w.min(area.right() - x);
        let ground = Style::default().bg(self.theme.c(line.bg()));
        self.buf.set_style(Rect::new(x, y, w, 1), ground);
        for c in x..x + w {
            self.buf[(c, y)].set_symbol(" ");
        }
        let mut at = x;
        for span in line.spans() {
            let room = (x + w).saturating_sub(at) as usize;
            if room == 0 {
                break;
            }
            let text = clip(span.text(), room);
            let style = self.style(span, line.bg());
            let (next, _) = self.buf.set_stringn(at, y, text, room, style);
            at = next;
        }
    }

    pub fn fill(&mut self, area: Rect, bg: C) {
        let style = Style::default().bg(self.theme.c(bg));
        self.buf.set_style(area, style);
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                self.buf[(x, y)].set_symbol(" ");
            }
        }
    }

    /// The salmon at (x, y), on the ground colour.
    pub fn logo(&mut self, x: u16, y: u16, size: LogoSize) -> (u16, u16) {
        let cells = logo_cells(size, self.theme.ground_rgb());
        let ground = self.theme.c(C::Ground);
        let area = *self.buf.area();
        for (dy, row) in cells.iter().enumerate() {
            let yy = y + dy.cells();
            if yy >= area.bottom() {
                break;
            }
            for (dx, cell) in row.iter().enumerate() {
                let xx = x + dx.cells();
                if xx >= area.right() {
                    break;
                }
                let mut style =
                    Style::default().bg(cell.bg().map_or(ground, |c| self.theme.rgb(c)));
                if let Some(fg) = cell.fg() {
                    style = style.fg(self.theme.rgb(fg));
                }
                let target = &mut self.buf[(xx, yy)];
                target.set_char(cell.ch());
                target.set_style(style);
            }
        }
        (
            cells.first().map_or(0, std::vec::Vec::len).cells(),
            cells.len().cells(),
        )
    }
}

fn tone_colour(tone: Tone) -> C {
    tone.colour()
}

/// The whole shell.
pub fn draw(app: &mut App, area: Rect, buf: &mut Buffer, theme: Theme) {
    let mut p = Painter { buf, theme };
    p.fill(area, C::Ground);
    let cols = area.width;
    let rows = area.height;
    let bar_rows: u16 = if app.form().rebuild().is_some() || app.form().dirty() {
        2
    } else {
        0
    };
    let notice_rows: u16 = u16::from(app.notice().is_some());
    let body_rows = rows
        .saturating_sub(HEADER + 1 + 1 + bar_rows + notice_rows)
        .max(6);
    let pane_cols = cols.saturating_sub(SIDEBAR + 1).max(30);
    let inner_cols = pane_cols.saturating_sub(2);
    app.lay_out(inner_cols as usize, body_rows as usize);

    Frame::header(app, &mut p, area);
    let sep = Line::new(
        vec![Span::new("─".repeat(cols as usize), C::Line)],
        C::Ground,
    );
    p.line(area.x, area.y + HEADER, cols, &sep);

    let top = area.y + HEADER + 1;
    sidebar(app, &mut p, area.x, top, body_rows);
    for i in 0..body_rows {
        p.line(
            area.x + SIDEBAR,
            top + i,
            1,
            &Line::new(vec![Span::new("│", C::Line)], C::Ground),
        );
    }
    let px = area.x + SIDEBAR + 1;
    match app.modal().clone() {
        None => p.pane_body(app, px, top, pane_cols, body_rows),
        Some(modal) => p.modal(&modal, px, top, pane_cols),
    }

    let mut y = top + body_rows;
    y += p.notice_bar(app, area.x, y, cols);
    if bar_rows > 0 {
        p.apply_bar(app, area.x, y, cols);
        y += 2;
    }
    Frame::footer(app, &mut p, area.x, y, cols);
}

fn sidebar(app: &App, p: &mut Painter<'_>, x: u16, top: u16, rows: u16) {
    let mut lines = Vec::new();
    match app.filter() {
        Some(f) => lines.push(Line::new(
            vec![
                Span::new(" / ", C::Accent).bold(),
                Span::new(f.clone(), C::Ink),
                Span::new("▏", C::Accent),
            ],
            C::Sunk,
        )),
        None => lines.push(Line::new(
            vec![Span::new(format!(" / {}", t("tui.searchPanes")), C::Faint)],
            C::Ground,
        )),
    }
    lines.push(Line::blank());
    let shown = app.shown_panes();
    for (i, pane) in shown.iter().enumerate() {
        let current = *pane == app.pane();
        let pointed =
            (app.focus() == Focus::Sidebar || app.filter().is_some()) && i == app.side_cursor();
        let mut label = Span::new(
            pane.label(),
            if current {
                C::Accent
            } else if pointed {
                C::Ink
            } else {
                C::Muted
            },
        );
        label.set_bold(current || pointed);
        lines.push(Line::new(
            vec![
                Span::new(if current { " ▌" } else { "  " }, C::Accent),
                label,
            ],
            if pointed {
                C::AccentWash
            } else if current {
                C::Sunk
            } else {
                C::Ground
            },
        ));
    }
    if app.filter().is_some() && shown.is_empty() {
        lines.push(Line::new(
            vec![Span::new(format!("  {}", t("tui.noPaneMatches")), C::Faint)],
            C::Ground,
        ));
    }
    for i in 0..rows {
        let line = lines.get(i as usize).cloned().unwrap_or_else(Line::blank);
        p.line(x, top + i, SIDEBAR, &line);
    }
}
