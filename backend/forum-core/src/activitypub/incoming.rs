use super::{Actor, Remote};
use crate::{
    error::{Error, Result},
    records::{Federated, Person},
};
use alloc::{
    format,
    string::{String, ToString},
};
use serde_json::Value;

/// What an activity from another server asks this blog to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Incoming {
    /// Its actor follows the blog from now on; posts go to `inbox`.
    Follow {
        inbox: String,
    },
    Unfollow,
    /// A reply to the article `slug`; [`Reply::read`] has its words.
    Reply {
        slug: String,
    },
    /// The note its actor wrote is gone.
    Delete {
        note: String,
    },
    /// Nothing a blog takes part in.
    Nothing,
}

impl Incoming {
    /// The activity in a request's `body`.
    /// # Errors
    /// When the body is not JSON.
    pub fn parse(body: &[u8]) -> Result<Value> {
        serde_json::from_slice(body).map_err(|_| Error::Invalid("not JSON".into()))
    }

    /// Whether the actor whose key signed the request is the one who acts.
    /// # Errors
    /// When they are two.
    pub fn from_signer(activity: &Value, actor: &Value) -> Result<()> {
        if activity["actor"].as_str() != actor["id"].as_str() {
            return Err(Error::Invalid("the activity is not from the signer".into()));
        }
        Ok(())
    }

    /// Reads an `activity` of `actor`, its signature checked, for the blog
    /// `me`.
    /// # Errors
    /// When a follower names no inbox.
    pub fn read(me: &Actor<'_>, activity: &Value, actor: &Value) -> Result<Incoming> {
        let object = &activity["object"];
        Ok(match activity["type"].as_str() {
            Some("Follow") if object.as_str() == Some(me.id().as_str()) => Incoming::Follow {
                inbox: Remote::inbox_of(actor)
                    .ok_or_else(|| Error::Invalid("the follower has no inbox".into()))?,
            },
            Some("Undo") if object["type"].as_str() == Some("Follow") => Incoming::Unfollow,
            // A reply to one of this person's posts: the post's address is
            // `<actor>/<slug>`.
            Some("Create") => object["inReplyTo"]
                .as_str()
                .and_then(|to| to.strip_prefix(&format!("{}/", me.id())))
                .map_or(Incoming::Nothing, |slug| Incoming::Reply {
                    slug: slug.to_string(),
                }),
            Some("Delete") => Incoming::Delete {
                note: object["id"]
                    .as_str()
                    .or_else(|| object.as_str())
                    .unwrap_or_default()
                    .to_string(),
            },
            _ => Incoming::Nothing,
        })
    }
}

/// A reply from another server, as the Forum keeps it.
#[derive(Debug)]
pub struct Reply<'a> {
    pub who: Person,
    pub text: String,
    pub note: Federated<'a>,
}

impl<'a> Reply<'a> {
    /// The note in a Create, which its actor must have written.
    /// # Errors
    /// When the note has no id or is someone else's.
    pub fn read(activity: &'a Value, actor: &'a Value) -> Result<Reply<'a>> {
        let note = &activity["object"];
        let author = Remote::id_of(actor);
        let id = note["id"]
            .as_str()
            .ok_or_else(|| Error::Invalid("the note has no id".into()))?;
        if note["attributedTo"].as_str() != Some(author) {
            return Err(Error::Invalid("the note is someone else's".into()));
        }
        Ok(Reply {
            who: Person {
                name: Remote::handle_of(actor),
                admin: false,
            },
            text: Remote::text_of(note["content"].as_str().unwrap_or_default()),
            note: Federated {
                note: id,
                actor: author,
            },
        })
    }
}
