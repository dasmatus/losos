//! The page that asks before signing out, for a link that did not come
//! from a page of this box. A plain form, like the sign-in page.

use super::markup::Page;
use alloc::format;
use alloc::string::String;

/// What the page shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct LeavePage {
    /// The name the box was opened by.
    host: String,
    /// Where to go after signing out, already checked.
    target: Option<String>,
    /// What shows that the form comes from this page
    /// (`form_proof`).
    proof: String,
}

impl LeavePage {
    /// The whole document.
    #[must_use]
    pub fn render(&self) -> String {
        let host = Page::escape(&self.host);
        let target = self.target.as_deref().map_or_default(Page::escape);
        let proof = Page::escape(&self.proof);
        format!(
            r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>Sign out · LosOS Login</title>
<link rel="stylesheet" href="/auth/tokens.css">
<link rel="stylesheet" href="/auth/login.css">
<script src="/auth/field.js" defer></script>
</head>
<body>
<main class="stage">
<section class="card" aria-labelledby="title">
<h1 id="title">Sign out?</h1>
<p class="lede">of {host}</p>
<form method="post" action="/auth/logout" class="form">
<input type="hidden" name="rd" value="{target}">
<input type="hidden" name="proof" value="{proof}">
<button type="submit" class="go">Sign out</button>
</form>
<p class="help"><a href="/">Stay signed in</a></p>
</section>
</main>
</body>
</html>
"#
        )
    }
}
