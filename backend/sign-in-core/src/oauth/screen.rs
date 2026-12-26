//! The approval page's markup: the sign-in page's frame and stylesheets,
//! no script, a form for each choice.

use super::codes::UserCode;
use super::waiting::Waiting;
use crate::page::markup::Page;
use alloc::format;
use alloc::string::String;
use core::fmt::Write;

/// What the approval page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    /// A box to type the code into; `unknown` when the last one was not live.
    Enter { unknown: bool },
    /// A live code: the client, the code, Approve and Deny.
    Ask(Waiting),
    /// The answer was kept.
    Done { client: String, approved: bool },
    /// This account may not approve clients.
    Locked,
    /// The form came from another site.
    Foreign,
}

impl Screen {
    fn title(&self) -> &'static str {
        match self {
            Self::Enter { .. } => "Connect a device",
            Self::Ask(_) => "Allow access?",
            Self::Done { approved: true, .. } => "Access allowed",
            Self::Done {
                approved: false, ..
            } => "Access denied",
            Self::Locked => "Not allowed",
            Self::Foreign => "Try again",
        }
    }

    fn body(&self, html: &mut String) {
        let _ = match self {
            Self::Enter { unknown } => {
                if *unknown {
                    html.push_str("<p class=\"notice\" role=\"alert\">That code is not waiting for an answer. It may have run out after ten minutes; start again on the device.</p>\n");
                }
                write!(html, r#"<form method="get" action="/auth/device" class="form">
<label class="field"><span>Code shown on the device</span>
<input name="user_code" autocomplete="off" autocapitalize="characters" spellcheck="false" required autofocus></label>
<button type="submit" class="go">Continue</button>
</form>
"#)
            }
            Self::Ask(waiting) => Self::ask(html, waiting),
            Self::Done { client, approved } => {
                let client = Page::escape(client);
                let line = if *approved {
                    format!("{client} is signed in. You can close this page and go back to it.")
                } else {
                    format!("{client} was not let in. You can close this page.")
                };
                writeln!(html, "<p class=\"lede\">{line}</p>")
            }
            Self::Locked => html.write_str("<p class=\"notice\" role=\"alert\">Your account is held to its own settings, so it cannot let apps or devices in. Ask an administrator.</p>\n"),
            Self::Foreign => html.write_str("<p class=\"notice\" role=\"alert\">This form was sent from another site. Open the link from the device again.</p>\n"),
        };
    }

    fn ask(html: &mut String, waiting: &Waiting) -> core::fmt::Result {
        let client = Page::escape(&waiting.client_name);
        let code = Page::escape(&waiting.user_code);
        let shown = Page::escape(&UserCode::Letters.display(&waiting.user_code));
        let offline = waiting
            .scope
            .split(' ')
            .any(|scope| scope == "offline_access");
        let lasting = if offline {
            " It stays signed in until you sign it out or it goes unused for a month."
        } else {
            ""
        };
        write!(
            html,
            r#"<p class="lede">{client} wants to act as you on this box.{lasting}</p>
<p class="lede">Check that the device shows this code: <strong>{shown}</strong></p>
<form method="post" action="/auth/device" class="form">
<input type="hidden" name="user_code" value="{code}">
<button type="submit" name="verdict" value="approve" class="go">Allow</button>
<button type="submit" name="verdict" value="deny" class="go quiet">Deny</button>
</form>
"#
        )
    }

    /// The whole document for a box opened as `host`.
    #[must_use]
    pub fn render(&self, host: &str) -> String {
        let mut html = String::with_capacity(4096);
        let title = self.title();
        let host = Page::escape(host);
        let _ = write!(
            html,
            r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>{title} · LosOS Login</title>
<link rel="stylesheet" href="/auth/tokens.css">
<link rel="stylesheet" href="/auth/login.css">
</head>
<body>
<main class="stage">
<section class="card" aria-labelledby="title">
<h1 id="title">{title}</h1>
<p class="lede">on {host}</p>
"#
        );
        self.body(&mut html);
        html.push_str(
            r#"</section>
<aside class="brand">
<p class="name"><img src="/auth/salmon.png" alt="" width="96" height="96">LosOS</p>
<p class="tag">Only allow a device you started signing in yourself.</p>
</aside>
</main>
</body>
</html>
"#,
        );
        html
    }
}

#[cfg(test)]
mod tests {
    use super::{Screen, Waiting};

    #[test]
    fn the_question_names_the_client_and_escapes_it() {
        let page = Screen::Ask(Waiting {
            client_name: "<b>LosOS terminal</b>".into(),
            user_code: "BCDFGHJK".into(),
            scope: "openid offline_access".into(),
        })
        .render("box.local");
        assert!(page.contains("&lt;b&gt;LosOS terminal"));
        assert!(page.contains("BCDF-GHJK"));
        assert!(page.contains("value=\"approve\"") && page.contains("value=\"deny\""));
        assert!(!page.contains("<script") && !page.contains("style="));
    }
}
