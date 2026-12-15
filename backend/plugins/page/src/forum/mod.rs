//! LosOS Forum and the blogs, drawn on the box (the `losos-forum` service,
//! backend/src/forum/) in the admin UI's own markup, like the pages without
//! JavaScript: one set of pages for every browser, script or not, for the
//! people of the box and for whoever reads it through an edge, and for
//! search engines, which find every topic and post at its own address.
//!
//! Everything a person writes arrives here already rendered and sanitized
//! by losos-mdx (`html` fields); everything else is text and escaped.
//! Forms post back to the same service; a channel's page also loads
//! `/forum/live.js`, which only fetches the newer messages this module
//! draws as a fragment, and the page works the same without it.

use crate::html::{el, El, Html};
use crate::i18n::{Messages, Var};
use crate::icons;
use crate::ui::{self, Size, Variant};

/// Where each half lives under the box's address.
#[derive(Clone, Copy)]
pub enum Site {
    Forum,
    Blog,
}

impl std::fmt::Display for Site {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

mod article;
mod blogs;
mod board;
mod channel;
mod editor;
mod lists;
mod parts;
mod topic;
pub use article::*;
pub use blogs::*;
pub use board::*;
pub use channel::*;
pub use editor::*;
pub use lists::*;
pub use parts::*;
pub use topic::*;

#[cfg(test)]
mod tests;
