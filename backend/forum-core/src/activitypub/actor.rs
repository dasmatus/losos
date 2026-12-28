use super::Vocabulary;
use crate::{records::Article, times::Times};
use alloc::{format, string::String, vec::Vec};
use serde_json::{json, Value};

/// The addresses of one person's actor on `origin` (`https://name.example`).
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Actor<'a> {
    origin: &'a str,
    name: &'a str,
}

impl Actor<'_> {
    #[must_use]
    pub fn id(&self) -> String {
        format!("{}/blog/{}", self.origin, self.name)
    }
    #[must_use]
    pub fn key_id(&self) -> String {
        format!("{}#main-key", self.id())
    }
    #[must_use]
    pub fn inbox(&self) -> String {
        format!("{}/inbox", self.id())
    }
    #[must_use]
    pub fn outbox(&self) -> String {
        format!("{}/outbox", self.id())
    }
    #[must_use]
    pub fn followers(&self) -> String {
        format!("{}/followers", self.id())
    }
    #[must_use]
    pub fn post(&self, slug: &str) -> String {
        format!("{}/{slug}", self.id())
    }

    /// The actor document.
    #[must_use]
    pub fn document(&self, display: &str, public_pem: &str) -> Value {
        json!({
            "@context": ["https://www.w3.org/ns/activitystreams", "https://w3id.org/security/v1"],
            "id": self.id(),
            "type": "Person",
            "preferredUsername": self.name,
            "name": display,
            "summary": "",
            "url": self.id(),
            "inbox": self.inbox(),
            "outbox": self.outbox(),
            "followers": self.followers(),
            "manuallyApprovesFollowers": false,
            "discoverable": true,
            "publicKey": {
                "id": self.key_id(),
                "owner": self.id(),
                "publicKeyPem": public_pem,
            },
        })
    }

    /// A blog post as an `ActivityStreams` Article.
    #[must_use]
    pub fn article(&self, article: &Article) -> Value {
        let mut object = json!({
            "id": self.post(article.slug()),
            "type": "Article",
            "attributedTo": self.id(),
            "name": article.title(),
            "summary": article.summary(),
            "content": article.html(),
            "mediaType": "text/html",
            "url": self.post(article.slug()),
            "published": Times::rfc3339(article.published()),
            "to": [Vocabulary::Public.text()],
            "cc": [self.followers()],
        });
        if let Some(updated) = article.updated() {
            object["updated"] = json!(Times::rfc3339(updated));
        }
        object
    }

    /// The article at its own address, as a document that stands alone.
    #[must_use]
    pub fn article_document(&self, article: &Article) -> Value {
        let mut document = self.article(article);
        document["@context"] = json!("https://www.w3.org/ns/activitystreams");
        document
    }

    /// `kind` (Create, Update) of a post, from this actor to the public.
    #[must_use]
    pub fn activity(&self, kind: &str, article: &Article) -> Value {
        let at = article.updated().unwrap_or(article.published());
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#{}-{at}", self.post(article.slug()), kind.to_ascii_lowercase()),
            "type": kind,
            "actor": self.id(),
            "published": Times::rfc3339(at),
            "to": [Vocabulary::Public.text()],
            "cc": [self.followers()],
            "object": self.article(article),
        })
    }

    /// What followers hear of a post just saved: that it is new when it is
    /// `fresh`, else that it changed.
    #[must_use]
    pub fn saved(&self, article: &Article, fresh: bool) -> Value {
        self.activity(if fresh { "Create" } else { "Update" }, article)
    }

    /// A post taken down at `now`.
    #[must_use]
    pub fn delete(&self, slug: &str, now: i64) -> Value {
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#delete-{now}", self.post(slug)),
            "type": "Delete",
            "actor": self.id(),
            "to": [Vocabulary::Public.text()],
            "object": { "id": self.post(slug), "type": "Tombstone" },
        })
    }

    /// The answer to a Follow, given at `now`.
    #[must_use]
    pub fn accept(&self, follow: &Value, now: i64) -> Value {
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#accept-{now}", self.id()),
            "type": "Accept",
            "actor": self.id(),
            "object": follow,
        })
    }

    /// The outbox: every post, newest first. A blog holds tens of posts,
    /// so one page is the whole collection.
    #[must_use]
    pub fn outbox_document(&self, articles: &[Article]) -> Value {
        let items: Vec<Value> = articles
            .iter()
            .map(|article| self.activity("Create", article))
            .collect();
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": self.outbox(),
            "type": "OrderedCollection",
            "totalItems": items.len(),
            "orderedItems": items,
        })
    }

    /// How many follow this blog; the list itself is theirs, not public.
    #[must_use]
    pub fn followers_document(&self, count: usize) -> Value {
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": self.followers(),
            "type": "OrderedCollection",
            "totalItems": count,
        })
    }
}
