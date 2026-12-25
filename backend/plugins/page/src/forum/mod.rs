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
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Viewer {
    name: Option<String>,
    admin: bool,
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
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(set(closed), build)]
pub struct Context<'a> {
    viewer: Viewer,
    /// Why nobody can write now (the gate is closed), as a sentence.
    closed: Option<&'a str>,
    /// Where LosOS Login signs a visitor in and returns them here.
    sign_in: Option<String>,
    /// A message to show once: what the last form did, or why it did not.
    flash: Option<(&'a str, String)>,
}

#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(build)]
pub struct CategoryView {
    slug: String,
    name: String,
    description: String,
    /// `topics` or `channel`.
    kind: String,
    topics: i64,
    posts: i64,
    /// The newest post: (topic id, its title, who, when).
    last: Option<(i64, String, String, String)>,
}

#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(build)]
pub struct TopicView {
    id: i64,
    category: String,
    category_name: String,
    title: String,
    author: String,
    when: String,
    replies: i64,
    pinned: bool,
    locked: bool,
    /// Where the thing it is the conversation under lives (a blog post).
    url: Option<String>,
}

#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(build)]
pub struct PostView {
    id: i64,
    author: String,
    author_label: String,
    /// Sanitized HTML.
    html: String,
    /// The words as written, for the edit form.
    body: String,
    when: String,
    edited: bool,
    /// From another server: shown with its handle, never editable here.
    remote: bool,
}

#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(build)]
pub struct ArticleView {
    author: String,
    author_label: String,
    slug: String,
    title: String,
    summary: String,
    html: String,
    body: String,
    when: String,
    updated: Option<String>,
}

/// One person's blog as [`Views::blog`] draws it: `handle` is how the
/// fediverse follows it, when the box has a public name; `more` says a
/// page after `page` has posts.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct BlogPage<'a> {
    name: &'a str,
    label: &'a str,
    articles: &'a [ArticleView],
    handle: Option<&'a str>,
    page: usize,
    more: bool,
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
