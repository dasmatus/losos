//! The sign-in page's markup: plain HTML and one stylesheet. Its two
//! scripts only show the passkey button and the moving pixel field; with
//! JavaScript off the form works the same, so Tor Browser at its safest
//! and I2P can sign in.

use alloc::string::String;
use core::fmt::Write;

/// What the page shows beside its form.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    /// The name the box was opened by.
    pub host: String,
    /// Where to go after signing in, already checked.
    pub target: Option<String>,
    /// The name typed last time, kept after a refusal.
    pub name: String,
    /// A line to show above the form.
    pub notice: Option<Notice>,
    /// What shows that the form comes from this page
    /// (`form_proof`).
    pub proof: String,
}

/// Why the form is shown again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// Wrong name or password, or a ban: one answer for all.
    Refused,
    /// The form came from another site.
    Foreign,
}

impl Notice {
    fn text(self) -> &'static str {
        match self {
            Self::Refused => "That name and password did not work. After three wrong tries, wait five minutes.",
            Self::Foreign => "This form was sent from another site. Open the sign-in page on the box and try again.",
        }
    }
}

impl Page {
    /// `text` with HTML's five special characters escaped.
    #[must_use]
    pub fn escape(text: &str) -> String {
        text.chars()
            .fold(String::with_capacity(text.len()), |mut out, letter| {
                match letter {
                    '&' => out.push_str("&amp;"),
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '"' => out.push_str("&quot;"),
                    '\'' => out.push_str("&#39;"),
                    _ => out.push(letter),
                }
                out
            })
    }

    /// The whole document.
    #[must_use]
    pub fn render(&self) -> String {
        let mut html = String::with_capacity(4096);
        let host = Self::escape(&self.host);
        let _ = write!(
            html,
            r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>Sign in · LosOS Login</title>
<link rel="stylesheet" href="/auth/tokens.css">
<link rel="stylesheet" href="/auth/login.css">
<script src="/auth/passkey.js" defer></script>
<script src="/auth/field.js" defer></script>
</head>
<body>
<main class="stage">
<section class="card" aria-labelledby="title">
<h1 id="title">Sign in</h1>
<p class="lede">to {host}</p>
"#
        );
        if let Some(notice) = self.notice {
            let _ = writeln!(
                html,
                "<p class=\"notice\" role=\"alert\">{}</p>",
                notice.text()
            );
        }
        let target = self.target.as_deref().map_or_default(Self::escape);
        let name = Self::escape(&self.name);
        let proof = Self::escape(&self.proof);
        let _ = write!(
            html,
            r#"<form method="post" action="/auth/" class="form">
<input type="hidden" name="rd" value="{target}">
<input type="hidden" name="proof" value="{proof}">
<label class="field"><span>Sign-in name</span>
<input name="username" value="{name}" autocomplete="username" autocapitalize="none" spellcheck="false" required autofocus></label>
<label class="field"><span>Password</span>
<input name="password" type="password" autocomplete="current-password" required></label>
<label class="keep"><input type="checkbox" name="remember" value="1"> Keep me signed in for a month</label>
<button type="submit" class="go">Continue</button>
</form>
<button type="button" class="passkey" data-passkey="first" hidden>Sign in with a passkey</button>
<p class="notice" role="alert" data-passkey-notice hidden></p>
<p class="help">Can't sign in? <a href="/handbook/manual/sign-in-and-spare-key">Get help</a></p>
</section>
<aside class="brand">
<p class="name"><img src="/auth/salmon.png" alt="" width="96" height="96">LosOS</p>
<p class="tag">One sign-in for the admin pages, LosOS Cloud and LosOS Repos on this box.</p>
</aside>
</main>
</body>
</html>
"#
        );
        html
    }
}

#[cfg(test)]
mod tests {
    use super::{Notice, Page};
    use alloc::string::String;

    #[test]
    fn escapes_what_a_visitor_typed() {
        let page = Page {
            host: "box.local".into(),
            target: Some("/x?a=1&b=\"2\"".into()),
            name: "<script>alert(1)</script>".into(),
            notice: Some(Notice::Refused),
            proof: String::new(),
        }
        .render();
        assert!(!page.contains("<script>"));
        assert!(page.contains("&lt;script&gt;"));
        assert!(page.contains("value=\"/x?a=1&amp;b=&quot;2&quot;\""));
        assert!(page.contains("role=\"alert\""));
    }

    #[test]
    fn has_no_inline_script_and_no_inline_style() {
        let page = Page::default().render();
        assert!(!page.contains("<script>"));
        assert_eq!(page.matches("<script").count(), 2);
        assert!(page.contains("<script src=\"/auth/passkey.js\" defer>"));
        assert!(page.contains("<script src=\"/auth/field.js\" defer>"));
        assert!(!page.contains("style="));
        assert!(!page.contains("<style"));
        assert!(!page.contains("Create an account"));
    }
}
