//! The document around a page's body: its head, its theme and its language.
//!
//! The referrer policy is `same-origin`, not `no-referrer`: under that one a
//! browser sends `Origin: null` with a form, and on plain http, where there
//! is no `Sec-Fetch-Site`, nothing would say the form is the box's own.

use crate::html::{el, Html};
use crate::shell::{Frame, Theme};
use alloc::format;
use alloc::string::{String, ToString};

impl Frame<'_> {
    /// The `<html>` around a body: the script page's head, without a script.
    #[must_use]
    pub fn document(&self, body: &Html) -> Html {
        let frame = self;
        let (locale, theme, title, assets) = (
            frame.m().locale(),
            frame.prefs().theme(),
            frame.title(),
            frame.assets(),
        );
        let accent = frame.person().and_then(|p| p.page_accent().as_deref());
        let mut head = Html::trusted(
            "<meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\"><meta name=\"color-scheme\" content=\"light dark\"><meta name=\"referrer\" content=\"same-origin\">",
        );
        if let Some(seconds) = frame.refresh() {
            head.push(
                el("meta")
                    .attr("http-equiv", "refresh")
                    .attr("content", &seconds.to_string()),
            );
        }
        head.push(el("title").text(title));
        if !assets.logo().is_empty() {
            head.push(
                el("link")
                    .attr("rel", "icon")
                    .attr("type", "image/png")
                    .attr("href", assets.logo()),
            );
        }
        for sheet in assets.styles() {
            head.push(el("link").attr("rel", "stylesheet").attr("href", sheet));
        }
        let theme_attr = match theme {
            Theme::Auto => String::new(),
            other => format!(" data-theme=\"{}\"", other.code()),
        };
        // Page names are lowercase words joined by dots (blocks.json).
        let page_attr = frame
            .page()
            .filter(|p| {
                p.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.')
            })
            .map_or_default(|p| format!(" data-page=\"{p}\""));
        // styles/index.css has a rule for each of these; teal is the default.
        let accent_attr = match accent {
            Some(a @ ("blue" | "violet" | "rose" | "amber" | "green")) => {
                format!(" data-person-accent=\"{a}\"")
            }
            _ => String::new(),
        };
        Html::trusted(format!(
            "<!doctype html><html lang=\"{}\"{}{}{} data-basic=\"\"><head>{}</head><body>{}</body></html>",
            locale.code(),
            theme_attr,
            page_attr,
            accent_attr,
            head.as_str(),
            body.as_str()
        ))
    }
}
