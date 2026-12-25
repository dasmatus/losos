//! Who may write, change, pin and remove what.

use crate::{
    error::{Error, Result},
    records::{Person, Post, Topic},
    reference::Reference,
};

/// The questions the store asks before it changes a record.
pub struct Rights;

impl Rights {
    /// New categories, pins and locks: administrators only.
    /// # Errors
    /// [`Error::Forbidden`] for everyone else.
    pub fn administer(who: &Person) -> Result<()> {
        if who.admin {
            Ok(())
        } else {
            Err(Error::Forbidden)
        }
    }

    /// Something `author` wrote: theirs, or an administrator's, to change.
    /// # Errors
    /// [`Error::Forbidden`] for everyone else.
    pub fn change(who: &Person, author: &str) -> Result<()> {
        if author != who.name && !who.admin {
            return Err(Error::Forbidden);
        }
        Ok(())
    }

    /// The words of a post. Nobody rewrites what another server said.
    /// # Errors
    /// When `who` may not change it, or it came from another server.
    pub fn edit(who: &Person, post: &Post) -> Result<()> {
        Rights::change(who, &post.author)?;
        if post.remote.is_some() {
            return Err(Error::Invalid(
                "a reply from another server cannot be edited here".into(),
            ));
        }
        Ok(())
    }

    /// A reply in a topic: a locked one takes only an administrator's.
    /// # Errors
    /// When the topic is locked.
    pub fn reply(who: &Person, topic: &Topic) -> Result<()> {
        if topic.locked && !who.admin {
            return Err(Error::Invalid("this topic is locked".into()));
        }
        Ok(())
    }

    /// A new topic in the category `slug` of this `kind`. Announcements are
    /// the administrators' to start.
    /// # Errors
    /// When the category is a channel, or not `who`'s to start topics in.
    pub fn start_topic(who: &Person, slug: &str, kind: &str) -> Result<()> {
        if kind != "topics" {
            return Err(Error::Invalid(
                "a channel has no topics; write in it".into(),
            ));
        }
        if slug == "announcements" && !who.admin {
            return Err(Error::Forbidden);
        }
        Ok(())
    }

    /// A topic and everything in it: its author's while nobody else has
    /// answered, an administrator's always.
    /// # Errors
    /// [`Error::Forbidden`] for everyone else.
    pub fn remove_topic(who: &Person, topic: &Topic) -> Result<()> {
        if !(who.admin || topic.author == who.name && topic.replies == 0) {
            return Err(Error::Forbidden);
        }
        Ok(())
    }

    /// Whether removing `post` removes its topic: the first post is the
    /// topic, except in a channel, which outlives its messages.
    #[must_use]
    pub fn takes_topic(post: i64, first: i64, topic: &Topic) -> bool {
        first == post && !Reference::is_channel(topic.reference.as_deref())
    }

    /// `who` with an administrator's rights, for the topic that goes with a
    /// first post they may remove.
    #[must_use]
    pub fn raised(who: &Person) -> Person {
        Person {
            name: who.name.clone(),
            admin: true,
        }
    }
}

#[cfg(test)]
mod tests;
