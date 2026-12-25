//! The form that signs in with the spare key, for a browser without
//! JavaScript.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

use losos_page::logs::PATH;

use crate::key::SpareKey;

/// What the form sent.
#[derive(Default)]
pub struct KeyForm {
    next: String,
    key: String,
}

impl KeyForm {
    /// Whether a form may be taken, by the browser's `Sec-Fetch-Site`: one
    /// on another site signs nobody in here.
    #[must_use]
    pub fn from_here(site: &str) -> bool {
        matches!(site, "" | "same-origin" | "none")
    }

    /// The form's fields. The last of two with one name counts.
    #[must_use]
    pub fn read<Text: Into<String>>(fields: impl IntoIterator<Item = (Text, Text)>) -> Self {
        let mut form = Self::default();
        for (name, value) in fields {
            match name.into().as_str() {
                "next" => form.next = value.into(),
                "key" => form.key = value.into(),
                _ => {}
            }
        }
        form
    }

    /// Where the sign-in goes on to: this page, never another one.
    #[must_use]
    pub fn next(&self) -> String {
        let query = self.next.strip_prefix(PATH);
        let stays = query.is_some_and(|query| {
            query.is_empty() || (query.starts_with('?') && !query.contains(['\r', '\n']))
        });
        if stays { &self.next } else { PATH }.to_owned()
    }

    /// The cookie for a form that carries the box's key. The other pages
    /// without JavaScript read it (`backend/plugins/basic/src/web.rs`).
    #[must_use]
    pub fn cookie(&self, kept: Option<&SpareKey>) -> Option<String> {
        let kept = kept.filter(|kept| kept.opens(&self.key))?;
        Some(format!(
            "losos_spare={}; Path=/basic; Secure; HttpOnly; SameSite=Strict",
            kept.as_str()
        ))
    }
}

#[cfg(test)]
mod tests;
