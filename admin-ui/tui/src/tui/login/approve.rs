//! Waiting for a sign-in to be approved elsewhere.

use super::super::app::Key;
use super::super::draw::Painter;
use super::super::model::{width, wrap, Line, Span};
use super::SignIn;
use crate::i18n::t;
use crate::num::Cells;
use crate::oidc::{Granted, OauthError};
use crate::theme::{LogoSize, Theme, C};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::sync::mpsc::Receiver;

impl SignIn {
    #[must_use]
    pub fn new(url: String, link: String, code: String) -> SignIn {
        SignIn {
            url,
            link,
            code,
            cancelled: false,
            done: false,
            rx: None,
            granted: None,
        }
    }

    /// `rx` is the device-code poll, running on another thread.
    #[must_use]
    pub fn waiting(
        url: String,
        link: String,
        code: String,
        rx: Receiver<std::result::Result<Granted, OauthError>>,
    ) -> SignIn {
        let mut screen = SignIn::new(url, link, code);
        screen.rx = Some(rx);
        screen
    }

    pub fn key(&mut self, key: Key) {
        if self.done {
            return;
        }
        if matches!(key, Key::Esc | Key::Interrupt | Key::Char('q')) {
            self.cancelled = true;
            self.done = true;
        }
    }

    pub fn poll(&mut self) {
        let Some(rx) = &self.rx else {
            return;
        };
        if let Ok(result) = rx.try_recv() {
            self.granted = Some(result);
            self.done = true;
        }
    }

    #[must_use]
    pub fn done(&self) -> bool {
        self.done
    }

    pub fn draw(&self, area: Rect, buf: &mut Buffer, theme: Theme) {
        let mut p = Painter::new(buf, theme);
        p.fill(area, C::Ground);
        let (logo_w, _) = p.logo(area.x, area.y + 1, LogoSize::Large);
        let text_cols = area.width.saturating_sub(40).max(30) as usize;
        let pad = |spans: Vec<Span>| {
            let mut all = vec![Span::raw("   ")];
            all.extend(spans);
            Line::new(all, C::Ground)
        };
        let mut lines = vec![
            pad(vec![
                Span::new("LosOS", C::Ink).bold(),
                Span::new(format!("  {}", t("tui.login.badge")), C::Faint),
            ]),
            pad(vec![Span::new(self.url.clone(), C::Muted)]),
            pad(vec![]),
        ];
        for text in wrap(&crate::tr!("tui.login.signIn", url = &self.url), text_cols) {
            lines.push(pad(vec![Span::new(text, C::Ink)]));
        }
        lines.push(pad(vec![]));
        // One row whenever the screen has the room, so the terminal finds one
        // link and a selection takes it whole; else broken before the query.
        let link_cols = area.width.saturating_sub(logo_w + 4) as usize;
        let parts = match self.link.split_once('?') {
            Some((head, query)) if width(&self.link) > link_cols => {
                vec![head.to_string(), format!("?{query}")]
            }
            _ => vec![self.link.clone()],
        };
        for text in parts.iter().flat_map(|part| wrap(part, link_cols.max(30))) {
            lines.push(pad(vec![Span::new(text, C::Accent)]));
        }
        lines.push(pad(vec![]));
        lines.push(pad(vec![Span::new(self.code.clone(), C::Ground)
            .on(C::Accent)
            .bold()]));
        lines.push(pad(vec![]));
        lines.push(pad(vec![Span::new(t("tui.login.waiting"), C::Faint)]));
        let (x, room) = (area.x + logo_w, area.width.saturating_sub(logo_w));
        for (i, line) in lines.iter().enumerate() {
            p.line(x, area.y + 1 + i.cells(), room, line);
        }
    }
}
