//! LosOS Forum and the blogs, drawn on the box in the admin UI's markup:
//! one set of pages for every browser, script or not, each topic at its
//! own address. What people write arrives already sanitized by losos-mdx;
//! everything else is escaped. A channel also loads `/forum/live.js`, which
//! only fetches newer messages; the page works the same without it.

use crate::html::{el, El, Html};
use crate::i18n::{Messages, Var};
use crate::icons;
use crate::ui::{self, Size, Variant};
use alloc::string::String;

/// Where each half lives under the box's address.
#[derive(Clone, Copy)]
pub enum Site {
    Forum,
    Blog,
}

impl core::fmt::Display for Site {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Site::Forum => "/forum",
            Site::Blog => "/blog",
        })
    }
}

/// Who is looking: a name when LosOS Login knows them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Viewer {
    pub name: Option<String>,
    pub admin: bool,
}

impl Viewer {
    #[must_use]
    pub fn signed_in(&self) -> bool {
        self.name.is_some()
    }
    #[must_use]
    pub fn is(&self, name: &str) -> bool {
        self.name.as_deref() == Some(name)
    }
}

/// What the page around the forum needs to say.
#[derive(Debug, Clone, Default)]
pub struct Context<'a> {
    pub viewer: Viewer,
    /// Why nobody can write now (the gate is closed), as a sentence.
    pub closed: Option<&'a str>,
    /// Where LosOS Login signs a visitor in and returns them here.
    pub sign_in: Option<String>,
    /// A message to show once: what the last form did, or why it did not.
    pub flash: Option<(&'a str, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct CategoryView {
    pub slug: String,
    pub name: String,
    pub description: String,
    /// `topics` or `channel`.
    pub kind: String,
    pub topics: i64,
    pub posts: i64,
    /// The newest post: (topic id, its title, who, when).
    pub last: Option<(i64, String, String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct TopicView {
    pub id: i64,
    pub category: String,
    pub category_name: String,
    pub title: String,
    pub author: String,
    pub when: String,
    pub replies: i64,
    pub pinned: bool,
    pub locked: bool,
    /// Where the thing it is the conversation under lives (a blog post).
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PostView {
    pub id: i64,
    pub author: String,
    pub author_label: String,
    /// Sanitized HTML.
    pub html: String,
    /// The words as written, for the edit form.
    pub body: String,
    pub when: String,
    pub edited: bool,
    /// From another server: shown with its handle, never editable here.
    pub remote: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ArticleView {
    pub author: String,
    pub author_label: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub html: String,
    pub body: String,
    pub when: String,
    pub updated: Option<String>,
}

/// One person's blog as [`Views::blog`] draws it: `handle` is how the
/// fediverse follows it, when the box has a public name; `more` says a
/// page after `page` has posts.
#[derive(Debug, Clone, Copy)]
pub struct BlogPage<'a> {
    pub name: &'a str,
    pub label: &'a str,
    pub articles: &'a [ArticleView],
    pub handle: Option<&'a str>,
    pub page: usize,
    pub more: bool,
}

/// Every Forum and blog page, one method each.
pub struct Views;

mod article;
mod blogs;
mod board;
mod channel;
mod editor;
mod lists;
mod parts;
mod topic;
pub use parts::*;

#[cfg(test)]
mod tests;
