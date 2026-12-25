//! The picker: which pinned host to open.

use super::super::app::Key;
use super::super::draw::Painter;
use super::super::model::{Line, Span};
use crate::i18n::t;
use crate::num::Cells;
use crate::theme::{LogoSize, Theme, C};
use crate::vault::HostRecord;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// The host's place in the list, or None when left.
type Picked = Option<usize>;

/// Which pinned host to open.
#[derive(losos_fields::Fields)]
#[fields(get(outcome))]
pub struct Picker {
    hosts: Vec<HostRecord>,
    index: usize,
    outcome: Option<Picked>,
}

impl Picker {
    #[must_use]
    pub fn new(hosts: Vec<HostRecord>) -> Picker {
        Picker {
            hosts,
            index: 0,
            outcome: None,
        }
    }

    pub fn key(&mut self, key: Key) {
        match key {
            Key::Up | Key::Char('k') => self.index = self.index.saturating_sub(1),
            Key::Down | Key::Char('j') => {
                self.index = (self.index + 1).min(self.hosts.len().saturating_sub(1));
            }
            Key::Enter => self.outcome = Some(Some(self.index)),
            Key::Char('q') | Key::Esc | Key::Interrupt => self.outcome = Some(None),
            _ => {}
        }
    }

    pub fn draw(&self, area: Rect, buf: &mut Buffer, theme: Theme) {
        let mut p = Painter::new(buf, theme);
        p.fill(area, C::Ground);
        let (logo_w, _) = p.logo(area.x, area.y + 1, LogoSize::Small);
        let w = area.width.saturating_sub(22).max(40);
        let mut lines = vec![
            Line::blank(),
            Line::new(vec![Span::new("  LosOS", C::Ink).bold()], C::Ground),
            Line::new(
                vec![Span::new(format!("  {}", t("tui.pick.title")), C::Muted)],
                C::Ground,
            ),
            Line::blank(),
        ];
        for (i, h) in self.hosts.iter().enumerate() {
            let here = i == self.index;
            let mut url = Span::new(h.url().clone(), if here { C::Accent } else { C::Ink });
            url.set_bold(here);
            lines.push(Line::new(
                vec![
                    Span::new(if here { " › " } else { "   " }, C::Accent).bold(),
                    url,
                    Span::new(format!("  {}", h.kind().word()), C::Faint),
                ],
                if here { C::AccentWash } else { C::Ground },
            ));
        }
        let x = area.x + logo_w;
        for (i, line) in lines.iter().enumerate() {
            p.line(x, area.y + i.cells(), w, line);
        }
    }
}
