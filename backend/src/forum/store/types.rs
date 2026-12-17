use super::{Connection, Mutex, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    /// `topics` (a board of threads) or `channel` (one live conversation).
    pub kind: String,
    pub position: i64,
    pub topics: i64,
    pub posts: i64,
    /// The newest post: its topic, author and time.
    pub last: Option<Last>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Last {
    pub topic: i64,
    pub title: String,
    pub author: String,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    pub id: i64,
    pub category: String,
    pub title: String,
    pub author: String,
    pub created: i64,
    pub bumped: i64,
    pub pinned: bool,
    pub locked: bool,
    pub replies: i64,
    #[serde(rename = "ref")]
    pub reference: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    pub id: i64,
    pub topic: i64,
    pub author: String,
    pub body: String,
    pub html: String,
    pub created: i64,
    pub edited: Option<i64>,
    /// For a reply from another server: the address of the note it was.
    pub remote: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub id: i64,
    pub author: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub body: String,
    pub html: String,
    pub published: i64,
    pub updated: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Follower {
    pub actor: String,
    pub inbox: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    pub id: i64,
    pub author: String,
    pub inbox: String,
    pub body: String,
    pub attempts: i64,
}

/// The person on the other end of a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    /// In LosOS Login's `losos-admins`: may pin, lock and remove anything.
    pub admin: bool,
}

pub struct Store {
    pub(super) conn: Mutex<Connection>,
}

/// A reply that came from another server: its note's id and the actor
/// whose signature brought it.
#[derive(Debug, Clone, Copy)]
pub struct Federated<'a> {
    pub note: &'a str,
    pub actor: &'a str,
}
