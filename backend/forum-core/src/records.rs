//! What the Forum and the blogs keep: categories, topics, posts, articles,
//! followers and deliveries.

use alloc::string::String;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(id, slug, name, description, kind, topics, posts, last),
    set(last),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    id: i64,
    slug: String,
    name: String,
    description: String,
    /// `topics` (a board of threads) or `channel` (one live conversation).
    kind: String,
    position: i64,
    topics: i64,
    posts: i64,
    /// The newest post: its topic, author and time.
    last: Option<Last>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
#[serde(rename_all = "camelCase")]
pub struct Last {
    topic: i64,
    title: String,
    author: String,
    at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(
        id, category, title, author, bumped, pinned, locked, replies, reference, url
    ),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    id: i64,
    category: String,
    title: String,
    author: String,
    created: i64,
    bumped: i64,
    pinned: bool,
    locked: bool,
    replies: i64,
    #[serde(rename = "ref")]
    reference: Option<String>,
    url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    id: i64,
    topic: i64,
    author: String,
    body: String,
    html: String,
    created: i64,
    edited: Option<i64>,
    /// For a reply from another server: the address of the note it was.
    remote: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    id: i64,
    author: String,
    slug: String,
    title: String,
    summary: String,
    body: String,
    html: String,
    published: i64,
    updated: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(inbox), take(inbox), new)]
pub struct Follower {
    actor: String,
    inbox: String,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Delivery {
    id: i64,
    author: String,
    inbox: String,
    body: String,
    attempts: i64,
}

impl Category {
    /// Whether it is one live conversation rather than a board of topics.
    #[must_use]
    pub fn is_channel(&self) -> bool {
        self.kind == "channel"
    }
}

impl Topic {
    /// The name of its category among `categories`, or the slug when it is
    /// not one of them.
    #[must_use]
    pub fn category_name(&self, categories: &[Category]) -> String {
        categories
            .iter()
            .find(|category| category.slug == self.category)
            .map_or_else(|| self.category.clone(), |category| category.name.clone())
    }
}

/// The person on the other end of a request.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new, build)]
pub struct Person {
    name: String,
    /// In LosOS Login's `losos-admins`: may pin, lock and remove anything.
    admin: bool,
}

impl Person {
    /// Whether the blog `name` is theirs. An administrator writes only in
    /// their own, too.
    #[must_use]
    pub fn owns_blog(&self, name: &str) -> bool {
        self.name == name
    }
}

/// A reply that came from another server: its note's id and the actor
/// whose signature brought it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get, new)]
pub struct Federated<'a> {
    note: &'a str,
    actor: &'a str,
}

#[cfg(test)]
mod tests;
