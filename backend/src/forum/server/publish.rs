use super::*;

// ── Publishing from LosOS Office ──────────────────────────────────────────

/// A document published as a post on the writer's own blog.
#[derive(Deserialize)]
pub(super) struct ApiArticle {
    pub(super) title: String,
    #[serde(default)]
    pub(super) slug: String,
    #[serde(default)]
    pub(super) summary: String,
    pub(super) body: String,
}

impl Api {
    /// `POST /api/forum/articles`: publish `body` (MDX) on the blog of the
    /// person nginx names, and tell their followers, as the blog's own
    /// form does. Answers the post and where it is read.
    pub(super) async fn api_publish(
        f: web::Data<Forum>,
        req: HttpRequest,
        body: web::Json<ApiArticle>,
    ) -> HttpResponse {
        let who = match Api::api_writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let b = body.into_inner();
        let name = who.name.clone();
        let result = Forms::blocking(&f, move |f| {
            let slug = Some(b.slug.trim()).filter(|s| !s.is_empty());
            let (a, fresh) = f.store.publish(&who, slug, &b.title, &b.summary, &b.body)?;
            let kind = if fresh { "Create" } else { "Update" };
            if let Err(e) = Articles::announce(f, &who.name, |actor| actor.activity(kind, &a)) {
                tracing::warn!(error = %e, "the post was saved but not sent to followers");
            }
            Ok(a)
        })
        .await;
        match result {
            Ok(a) => {
                let url = page::Links::article(&name, &a.slug);
                Api::api_ok(json!({ "article": a, "url": url }))
            }
            Err(e) => Api::api_error(&e),
        }
    }
}
