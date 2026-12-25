use super::{json, Caller, Deserialize, Error, Forum, Given, Refusal, Reply};

#[derive(Deserialize)]
pub(super) struct ApiComment {
    #[serde(rename = "ref")]
    pub(super) reference: String,
    pub(super) title: String,
    pub(super) url: Option<String>,
    pub(super) body: String,
    /// Only the signed-in person may be the author over HTTP; a different
    /// name is refused rather than taken.
    pub(super) author: Option<String>,
}

/// The blogs' comment contract, for any app on the box.
pub(super) struct Comments;

impl Comments {
    /// The conversation under `ref`: no topic and no posts while nobody has
    /// said anything.
    pub(super) fn under(forum: &Forum, given: &Given<'_>) -> Reply {
        let reference = given.query("ref").unwrap_or_default();
        if reference.is_empty() {
            return Err(Refusal::Store(Error::Invalid("ref is needed".into())));
        }
        let topic = forum.store.topic_by_ref(&reference)?;
        let posts = match &topic {
            Some(topic) => forum.store.posts(topic.id, 0)?,
            None => Vec::new(),
        };
        Ok(json!({ "topic": topic, "posts": posts }))
    }

    /// A comment under `ref`, which opens its topic in Blog comments the
    /// first time.
    pub(super) fn comment(forum: &Forum, caller: &Caller, given: &Given<'_>) -> Reply {
        let who = caller.writer(forum)?;
        let new: ApiComment = given.input()?;
        if new.author.is_some_and(|author| author != who.name) {
            return Err(Refusal::Store(Error::Forbidden));
        }
        let url = new.url.unwrap_or_default();
        let (topic, post) =
            forum
                .store
                .comment(who, &new.reference, &new.title, &url, &new.body, None)?;
        Ok(json!({ "topic": topic, "post": post }))
    }
}
