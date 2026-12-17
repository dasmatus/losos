use super::{json, Article, Signatures, Value, Vocabulary};

/// The addresses of one person's actor on `origin` (`https://name.example`).
pub struct Actor<'a> {
    pub origin: &'a str,
    pub name: &'a str,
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
    pub fn article(&self, a: &Article) -> Value {
        let mut object = json!({
            "id": self.post(&a.slug),
            "type": "Article",
            "attributedTo": self.id(),
            "name": a.title,
            "summary": a.summary,
            "content": a.html,
            "mediaType": "text/html",
            "url": self.post(&a.slug),
            "published": Signatures::rfc3339(a.published),
            "to": [Vocabulary::Public.text()],
            "cc": [self.followers()],
        });
        if let Some(updated) = a.updated {
            object["updated"] = json!(Signatures::rfc3339(updated));
        }
        object
    }

    /// `kind` (Create, Update) of a post, from this actor to the public.
    #[must_use]
    pub fn activity(&self, kind: &str, a: &Article) -> Value {
        let at = a.updated.unwrap_or(a.published);
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#{}-{}", self.post(&a.slug), kind.to_ascii_lowercase(), at),
            "type": kind,
            "actor": self.id(),
            "published": Signatures::rfc3339(at),
            "to": [Vocabulary::Public.text()],
            "cc": [self.followers()],
            "object": self.article(a),
        })
    }

    /// A post taken down.
    #[must_use]
    pub fn delete(&self, slug: &str) -> Value {
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#delete-{}", self.post(slug), crate::forum::store::Text::now()),
            "type": "Delete",
            "actor": self.id(),
            "to": [Vocabulary::Public.text()],
            "object": { "id": self.post(slug), "type": "Tombstone" },
        })
    }

    /// The answer to a Follow.
    #[must_use]
    pub fn accept(&self, follow: &Value) -> Value {
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#accept-{}", self.id(), crate::forum::store::Text::now()),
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
            .map(|a| self.activity("Create", a))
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
