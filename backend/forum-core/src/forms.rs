//! The forms the pages send, as a browser posts them.

use alloc::string::{String, ToString};
use serde::Deserialize;

#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get, take)]
pub struct BodyForm {
    body: String,
}

#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct TopicForm {
    title: String,
    body: String,
}

#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct CategoryForm {
    slug: String,
    name: String,
    #[serde(default)]
    description: String,
    kind: String,
}

#[derive(Debug, Deserialize)]
pub struct ModerateForm {
    pinned: Option<String>,
    locked: Option<String>,
}

impl ModerateForm {
    /// What to set the pin and the lock to; `None` leaves one as it is.
    #[must_use]
    pub fn flags(&self) -> (Option<bool>, Option<bool>) {
        let flag = |text: &Option<String>| text.as_ref().map(|text| text == "1");
        (flag(&self.pinned), flag(&self.locked))
    }
}

#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get(title, summary, body))]
pub struct ArticleForm {
    title: String,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    summary: String,
    body: String,
}

impl ArticleForm {
    /// The address to save under: the post's own when it is being rewritten,
    /// else the one typed into the form, if any.
    #[must_use]
    pub fn wanted(&self, rewriting: Option<String>) -> Option<String> {
        rewriting.or_else(|| Some(self.slug.trim().to_string()).filter(|slug| !slug.is_empty()))
    }
}

#[cfg(test)]
mod tests;
