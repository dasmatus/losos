use super::{json, page, Articles, Caller, Deserialize, Forum, Given, Reply};

/// A document published as a post on the writer's own blog.
#[derive(Deserialize)]
pub(super) struct ApiArticle {
    pub(super) title: String,
    pub(super) slug: Option<String>,
    pub(super) summary: Option<String>,
    pub(super) body: String,
}

/// Publishing from LosOS Office.
pub(super) struct Publishing;

impl Publishing {
    /// Publishes `body` (MDX) on the blog of the person nginx names, and
    /// tells their followers, as the blog's own form does. Answers the post
    /// and where it is read.
    pub(super) fn publish(forum: &Forum, caller: &Caller, given: &Given<'_>) -> Reply {
        let who = caller.writer(forum)?;
        let new: ApiArticle = given.input()?;
        let slug = new.slug.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let summary = new.summary.unwrap_or_default();
        let (article, fresh) = forum
            .store
            .publish(who, slug, &new.title, &summary, &new.body)?;
        let kind = if fresh { "Create" } else { "Update" };
        let sent = Articles::announce(forum, &who.name, |actor| actor.activity(kind, &article));
        if let Err(e) = sent {
            tracing::warn!(error = %e, "the post was saved but not sent to followers");
        }
        let url = page::Links::article(&who.name, &article.slug);
        Ok(json!({ "article": article, "url": url }))
    }
}
