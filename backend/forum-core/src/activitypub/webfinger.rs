use super::{Actor, Vocabulary};
use alloc::{format, string::String};
use serde_json::{json, Value};

/// `WebFinger`: how another server finds a blog's actor from `name@host`.
pub struct WebFinger;

impl WebFinger {
    /// `GET /.well-known/webfinger?resource=acct:<name>@<host>`: the name in it
    /// when it is one on `host`.
    #[must_use]
    pub fn name<'a>(resource: &'a str, host: &str) -> Option<&'a str> {
        let acct = resource.strip_prefix("acct:")?;
        let (name, at) = acct.rsplit_once('@')?;
        (at.eq_ignore_ascii_case(host) && !name.is_empty()).then_some(name)
    }

    /// How the fediverse writes a blog's name: `@name@host`.
    #[must_use]
    pub fn handle(name: &str, host: &str) -> String {
        format!("@{name}@{host}")
    }

    /// The `WebFinger` document that points at `name`'s actor.
    #[must_use]
    pub fn document(origin: &str, host: &str, name: &str) -> Value {
        let actor = Actor::new(origin, name);
        json!({
            "subject": format!("acct:{name}@{host}"),
            "aliases": [actor.id()],
            "links": [
                { "rel": "self", "type": Vocabulary::ActivityJson.text(), "href": actor.id() },
                { "rel": "http://webfinger.net/rel/profile-page", "type": "text/html", "href": actor.id() },
            ],
        })
    }
}
