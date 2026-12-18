use super::{json, web, Api, Deserialize, Error, Forms, Forum, HttpRequest, HttpResponse};

#[derive(Deserialize)]
pub(super) struct ApiComment {
    #[serde(rename = "ref")]
    pub(super) reference: String,
    pub(super) title: String,
    #[serde(default)]
    pub(super) url: String,
    pub(super) body: String,
    /// Only the signed-in person may be the author over HTTP; a different
    /// name is refused rather than taken.
    pub(super) author: Option<String>,
}

/// The blogs' comment contract (`/api/forum/comments`).
pub(super) struct Comments;

impl Comments {
    /// `GET /api/forum/comments?ref=…`: the conversation under something,
    /// `{topic: null, posts: []}` while nobody has said anything.
    pub(super) async fn api_comments(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
        let reference = url::form_urlencoded::parse(req.query_string().as_bytes())
            .find(|(k, _)| k == "ref")
            .map(|(_, v)| v.into_owned())
            .unwrap_or_default();
        if reference.is_empty() {
            return Api::api_error(&Error::Invalid("ref is needed".into()));
        }
        match Forms::blocking(&f, move |f| {
            let t = f.store.topic_by_ref(&reference)?;
            let posts = match &t {
                Some(t) => f.store.posts(t.id, 0)?,
                None => Vec::new(),
            };
            Ok((t, posts))
        })
        .await
        {
            Ok((t, p)) => Api::api_ok(json!({ "topic": t, "posts": p })),
            Err(e) => Api::api_error(&e),
        }
    }

    /// `POST /api/forum/comments {ref, title, url, body, author?}`: a comment
    /// under something, which opens its topic in Blog comments the first time.
    pub(super) async fn api_comment(
        f: web::Data<Forum>,
        req: HttpRequest,
        body: web::Json<ApiComment>,
    ) -> HttpResponse {
        let who = match Api::api_writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let b = body.into_inner();
        if b.author.as_deref().is_some_and(|a| a != who.name) {
            return Api::api_error(&Error::Forbidden);
        }
        match Forms::blocking(&f, move |f| {
            f.store
                .comment(&who, &b.reference, &b.title, &b.url, &b.body, None)
        })
        .await
        {
            Ok((t, p)) => Api::api_ok(json!({ "topic": t, "post": p })),
            Err(e) => Api::api_error(&e),
        }
    }
}
