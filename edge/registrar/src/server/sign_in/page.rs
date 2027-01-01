//! The sign-in page: one sentence with a gap for the name, as the app asks
//! it (`admin-ui/app/src/native`). No script and no request of its own.

use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;

use super::super::provider::Lang;

/// The page in one language.
pub(super) struct Page {
    lang: Lang,
}

impl Page {
    pub(super) fn new(lang: Lang) -> Self {
        Self { lang }
    }

    /// The question.
    pub(super) fn asking(&self, status: StatusCode) -> Response {
        let (before, label, after, go) = self.question();
        let form = format!(
            r#"<form method="post" action="/sign-in">
<h1><label for="name">{before}</label> <input id="name" name="name" aria-label="{label}" placeholder="{label}" autocomplete="username" autocapitalize="off" autocorrect="off" spellcheck="false" maxlength="128" required autofocus>{after}</h1>
<button type="submit">{go}</button>
</form>"#
        );
        self.answer(status, &form)
    }

    /// No box of this edge answers now.
    pub(super) fn empty(&self) -> Response {
        let (none, again) = self.none();
        let body = format!(r#"<h1>{none}</h1><a href="/sign-in">{again}</a>"#);
        self.answer(StatusCode::SERVICE_UNAVAILABLE, &body)
    }

    fn title(&self) -> &'static str {
        match self.lang {
            Lang::En => "Open my box",
            Lang::Sk => "Otvoriť moje zariadenie",
            Lang::De => "Meine Box öffnen",
        }
    }

    /// The sentence before its gap, the gap, the rest and the button.
    fn question(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self.lang {
            Lang::En => ("I am", "your name", "", "Open my box"),
            Lang::Sk => ("Som", "vaše meno", "", "Otvoriť moje zariadenie"),
            Lang::De => ("Ich bin", "dein Name", "", "Meine Box öffnen"),
        }
    }

    fn none(&self) -> (&'static str, &'static str) {
        match self.lang {
            Lang::En => ("No box answers here right now", "Ask again"),
            Lang::Sk => ("Žiadne zariadenie tu teraz neodpovedá", "Skúsiť znova"),
            Lang::De => ("Hier antwortet gerade keine Box", "Noch einmal fragen"),
        }
    }

    fn answer(&self, status: StatusCode, body: &str) -> Response {
        let salmon = base64::engine::general_purpose::STANDARD.encode(include_bytes!(
            "../../../../../admin-ui/themes/brand/salmon-128.png"
        ));
        let html = format!(
            r#"<!doctype html>
<html lang="{code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>{title}</title>
<style>{style}</style>
</head>
<body>
<main>{body}</main>
<img src="data:image/png;base64,{salmon}" alt="" width="128" height="128">
</body>
</html>
"#,
            code = self.lang.code(),
            title = self.title(),
            style = include_str!("page.css"),
        );
        let headers = [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
            // No `form-action`: it would also stop the form's way on to the
            // box, whose address is not known here.
            (
                header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; frame-ancestors 'none'",
            ),
            (header::REFERRER_POLICY, "no-referrer"),
        ]
        .map(|(name, value)| (name, HeaderValue::from_static(value)));
        (status, headers, html).into_response()
    }
}
