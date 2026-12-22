//! The two stylesheets this plugin writes itself: the count of changes not
//! applied yet, and the person's background.

use crate::host::Host;
use crate::{view, web};
use losos_page::i18n::{Locale, Var};
use losos_plugin::{Request, Response};

pub(crate) struct Sheets;

impl Sheets {
    /// The plural of "N changes not applied yet" for every N a pane can have,
    /// as a counter style the Apply bar's CSS counter is written in.
    pub(crate) fn counts(host: &mut dyn Host, req: &Request) -> Response {
        let locale = web::query(req, "lang")
            .and_then(|l| Locale::from_code(&l))
            .unwrap_or(Locale::En);
        let m = view::messages(host, locale);
        let symbols: Vec<String> = (1..=24)
            .map(|n| {
                let text = m.tv("settings.applyBar.pending", &[("count", Var::Number(n))]);
                let quoted: String = text
                    .chars()
                    .map(|c| match c {
                        '"' | '\\' => format!("\\{c}"),
                        c if c.is_control() => " ".to_string(),
                        c => c.to_string(),
                    })
                    .collect();
                format!("\"{quoted}\"")
            })
            .collect();
        let css = format!(
            "@counter-style basic-pending {{ system: fixed; symbols: {}; fallback: decimal; }}\n",
            symbols.join(" ")
        );
        Response::bytes(200, "text/css; charset=utf-8", css.into_bytes())
            .header("cache-control", "public, max-age=300")
            .header("x-content-type-options", "nosniff")
    }

    /// The person's background as a stylesheet, from the query the page wrote
    /// ([`view::Backdrop::sheet`]); anything else is an empty sheet. Cached:
    /// another picture or veil is another address.
    pub(crate) fn look(req: &Request) -> Response {
        let backdrop = web::query(req, "bg").and_then(|url| {
            let veil = web::query(req, "veil")?.parse().ok()?;
            Some(view::Backdrop { url, veil }).filter(view::Backdrop::sound)
        });
        let css = backdrop.map_or_default(|b| b.css());
        Response::bytes(200, "text/css; charset=utf-8", css.into_bytes())
            .header("cache-control", "private, max-age=31536000, immutable")
            .header("x-content-type-options", "nosniff")
    }
}
