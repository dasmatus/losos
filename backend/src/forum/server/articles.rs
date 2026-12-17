use super::{
    ap, json, page, store, web, Actor, ArticleForm, Blogs, Forms, Forum, Frames, HttpRequest,
    HttpResponse, Inbox, PostView, Requests, Saving, StatusCode, Value, Views,
};

/// The blog article pages and the writer's form.
pub(super) struct Articles;

impl Articles {
    pub(super) async fn article(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<(String, String)>,
    ) -> HttpResponse {
        let (name, slug) = path.into_inner();
        if ap::Federation::wants_activity(Requests::header(&req, "accept")) {
            let Some(origin) = f.federating() else {
                return HttpResponse::NotFound().finish();
            };
            let (blog_name, article_slug) = (name.clone(), slug.clone());
            return match Forms::blocking(&f, move |f| f.store.article(&blog_name, &article_slug))
                .await
            {
                Ok(a) => {
                    let mut doc = Actor {
                        origin: &origin,
                        name: &name,
                    }
                    .article(&a);
                    doc["@context"] = json!("https://www.w3.org/ns/activitystreams");
                    Blogs::activity_json(&doc)
                }
                Err(_) => HttpResponse::NotFound().finish(),
            };
        }
        let c = Frames::ctx(&f, &req);
        let (blog_name, article_slug) = (name.clone(), slug.clone());
        let found = Forms::blocking(&f, move |f| {
            let a = f.store.article(&blog_name, &article_slug)?;
            let topic = f
                .store
                .topic_by_ref(&Inbox::comment_ref(&blog_name, &article_slug))?;
            let comments = match &topic {
                Some(t) => f.store.posts(t.id, 0)?,
                None => Vec::new(),
            };
            Ok((a, topic.map(|t| t.id), comments))
        })
        .await;
        let Ok((a, topic_id, comments)) = found else {
            return Views::missing(f, req).await;
        };
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let views: Vec<PostView> = comments.iter().map(|p| Views::post_view(&f, p)).collect();
        let main = page::Views::article(&c.m, &cx, &Views::article_view(&f, &a), &views, topic_id);
        Frames::render(&f, &req, &c, &a.title, "blog", StatusCode::OK, main).await
    }

    pub(super) async fn write_page(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        let name = path.into_inner();
        let c = Frames::ctx(&f, &req);
        if c.who.as_ref().map(|p| p.name.as_str()) != Some(name.as_str()) {
            return Forms::see_other(&format!("/auth/?rd={}", req.path()));
        }
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let main = page::Views::editor(&c.m, &cx, &name, None);
        Frames::render(
            &f,
            &req,
            &c,
            &c.m.t("blog.write"),
            "blog",
            StatusCode::OK,
            main,
        )
        .await
    }

    pub(super) async fn edit_page(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<(String, String)>,
    ) -> HttpResponse {
        let (name, slug) = path.into_inner();
        let c = Frames::ctx(&f, &req);
        if c.who.as_ref().map(|p| p.name.as_str()) != Some(name.as_str()) {
            return Forms::see_other(&format!("/auth/?rd={}", req.path()));
        }
        let (blog_name, article_slug) = (name.clone(), slug.clone());
        let Ok(a) = Forms::blocking(&f, move |f| f.store.article(&blog_name, &article_slug)).await
        else {
            return Views::missing(f, req).await;
        };
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let main = page::Views::editor(&c.m, &cx, &name, Some(&Views::article_view(&f, &a)));
        Frames::render(
            &f,
            &req,
            &c,
            &c.m.t("blog.editTitle"),
            "blog",
            StatusCode::OK,
            main,
        )
        .await
    }

    /// Sends `activity` to everyone who follows `name`, when the box federates.
    pub(super) fn announce(
        f: &Forum,
        name: &str,
        activity: impl FnOnce(&Actor<'_>) -> Value,
    ) -> store::Result<()> {
        let Some(origin) = f.federating() else {
            return Ok(());
        };
        let inboxes: Vec<String> = f
            .store
            .followers(name)?
            .into_iter()
            .map(|x| x.inbox)
            .collect();
        if inboxes.is_empty() {
            return Ok(());
        }
        let body = activity(&Actor {
            origin: &origin,
            name,
        })
        .to_string();
        f.store.queue(name, &inboxes, &body)
    }

    pub(super) async fn publish(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
        form: web::Form<ArticleForm>,
    ) -> HttpResponse {
        Saving::save_article(f, req, path.into_inner(), None, form.into_inner()).await
    }

    pub(super) async fn republish(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<(String, String)>,
        form: web::Form<ArticleForm>,
    ) -> HttpResponse {
        let (name, slug) = path.into_inner();
        Saving::save_article(f, req, name, Some(slug), form.into_inner()).await
    }
}
