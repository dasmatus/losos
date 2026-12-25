//! The forms the pages send, as a browser posts them.

use alloc::string::{String, ToString};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct BodyForm {
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct TopicForm {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct CategoryForm {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub kind: String,
}

#[derive(Debug, Deserialize)]
pub struct ModerateForm {
    pub pinned: Option<String>,
    pub locked: Option<String>,
}

impl ModerateForm {
    /// What to set the pin and the lock to; `None` leaves one as it is.
    #[must_use]
    pub fn flags(&self) -> (Option<bool>, Option<bool>) {
        let flag = |text: &Option<String>| text.as_ref().map(|text| text == "1");
        (flag(&self.pinned), flag(&self.locked))
    }
}

#[derive(Debug, Deserialize)]
pub struct ArticleForm {
    pub title: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub summary: String,
    pub body: String,
}

impl ArticleForm {
    /// The address to save under: the post's own when it is being rewritten,
    /// else the one typed into the form, if any.
    #[must_use]
    pub fn wanted(&self, rewriting: Option<String>) -> Option<String> {
        rewriting.or_else(|| Some(self.slug.trim().to_string()).filter(|slug| !slug.is_empty()))
    }
}

#[test]
fn a_flag_is_one_or_off_or_not_sent() {
    let form = ModerateForm {
        pinned: Some("1".into()),
        locked: None,
    };
    assert_eq!(form.flags(), (Some(true), None));
    let form = ModerateForm {
        pinned: None,
        locked: Some("0".into()),
    };
    assert_eq!(form.flags(), (None, Some(false)));
}

#[test]
fn a_rewritten_post_keeps_its_address() {
    let mut form = ArticleForm {
        title: "x".into(),
        slug: " typed ".into(),
        summary: String::new(),
        body: "y".into(),
    };
    assert_eq!(form.wanted(Some("old".into())).as_deref(), Some("old"));
    assert_eq!(form.wanted(None).as_deref(), Some("typed"));
    form.slug = " ".into();
    assert_eq!(form.wanted(None), None);
}
