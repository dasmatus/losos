//! The second step's page: a code from the authenticator app in a plain
//! form, and a passkey button the page's script shows. With no factor left
//! (an administrator removed them) it says whom to ask.

use super::markup::Page;
use alloc::string::String;
use core::fmt::Write;

/// What the second step shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SecondPage {
    pub host: String,
    pub target: Option<String>,
    pub name: String,
    pub app: bool,
    pub passkeys: bool,
    pub notice: Option<SecondNotice>,
}

/// Why the page is shown again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecondNotice {
    /// A wrong or used code, or a ban.
    Refused,
    /// The form came from another site.
    Foreign,
}

impl SecondNotice {
    fn text(self) -> &'static str {
        match self {
            Self::Refused => "That code did not work. Wait for the next one; after three wrong codes, wait five minutes.",
            Self::Foreign => "This form was sent from another site. Open the sign-in page on the box and try again.",
        }
    }
}

impl SecondPage {
    /// The whole document.
    #[must_use]
    pub fn render(&self) -> String {
        let mut html = String::with_capacity(4096);
        let host = Page::escape(&self.host);
        let name = Page::escape(&self.name);
        let target = self.target.as_deref().map_or_default(Page::escape);
        let _ = write!(
            html,
            r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>Second step · LosOS Login</title>
<link rel="stylesheet" href="/auth/tokens.css">
<link rel="stylesheet" href="/auth/login.css">
<script src="/auth/passkey.js" defer></script>
<script src="/auth/field.js" defer></script>
</head>
<body>
<main class="stage">
<section class="card" aria-labelledby="title">
<h1 id="title">Second step</h1>
<p class="lede">{name} on {host}</p>
"#
        );
        if let Some(notice) = self.notice {
            let _ = writeln!(
                html,
                "<p class=\"notice\" role=\"alert\">{}</p>",
                notice.text()
            );
        }
        if self.app {
            let _ = write!(
                html,
                r#"<form method="post" action="/auth/second" class="form">
<input type="hidden" name="rd" value="{target}">
<label class="field"><span>Code from your authenticator app</span>
<input name="code" inputmode="numeric" pattern="[0-9]{{6}}" maxlength="6" autocomplete="one-time-code" required autofocus></label>
<button type="submit" class="go">Continue</button>
</form>
"#
            );
        }
        if self.passkeys {
            let _ = writeln!(
                html,
                r#"<input type="hidden" name="rd" value="{target}" form="none" data-passkey-target>
<button type="button" class="passkey" data-passkey="second" hidden>Use a passkey</button>
<p class="notice" role="alert" data-passkey-notice hidden></p>"#
            );
        }
        if !self.app && !self.passkeys {
            html.push_str("<p class=\"notice\" role=\"alert\">This account has no authenticator app or passkey any more. Ask an administrator of the box to let you in again.</p>\n");
        }
        html.push_str(
            r#"<p class="help"><a href="/auth/logout?rd=%2Fauth%2F">Use another account</a></p>
</section>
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
    use super::{SecondNotice, SecondPage};

    #[test]
    fn shows_what_the_person_has() {
        let both = SecondPage {
            host: "box.local".into(),
            target: Some("/cloud/\"x".into()),
            name: "<eva>".into(),
            app: true,
            passkeys: true,
            notice: Some(SecondNotice::Refused),
        }
        .render();
        assert!(both.contains("action=\"/auth/second\""));
        assert!(both.contains("data-passkey=\"second\""));
        assert!(both.contains("&lt;eva&gt;") && !both.contains("<eva>"));
        assert!(both.contains("value=\"/cloud/&quot;x\""));
        assert!(!both.contains("<script>"));
        let none = SecondPage::default().render();
        assert!(!none.contains("/auth/second") && !none.contains("data-passkey="));
        assert!(none.contains("Ask an administrator"));
    }
}
