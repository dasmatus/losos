use super::*;

pub(super) async fn article(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<(String, String)>,
) -> HttpResponse {
    let (name, slug) = path.into_inner();
    if ap::wants_activity(header(&req, "accept")) {
        let Some(origin) = f.federating() else {
            return HttpResponse::NotFound().finish();
        };
        let (n, s) = (name.clone(), slug.clone());
        return match blocking(&f, move |f| f.store.article(&n, &s)).await {
            Ok(a) => {
                let mut doc = Actor {
                    origin: &origin,
                    name: &name,
                }
                .article(&a);
                doc["@context"] = json!("https://www.w3.org/ns/activitystreams");
                activity_json(&doc)
            }
            Err(_) => HttpResponse::NotFound().finish(),
        };
    }
    let c = ctx(&f, &req);
    let (n, s) = (name.clone(), slug.clone());
    let found = blocking(&f, move |f| {
        let a = f.store.article(&n, &s)?;
        let topic = f.store.topic_by_ref(&comment_ref(&n, &s))?;
        let comments = match &topic {
            Some(t) => f.store.posts(t.id, 0)?,
            None => Vec::new(),
        };
        Ok((a, topic.map(|t| t.id), comments))
    })
    .await;
    let Ok((a, topic_id, comments)) = found else {
        return missing(f, req).await;
    };
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let views: Vec<PostView> = comments.iter().map(|p| post_view(&f, p)).collect();
    let main = page::article(&c.m, &cx, &article_view(&f, &a), &views, topic_id);
    render(&f, &req, &c, &a.title, "blog", StatusCode::OK, main).await
}

pub(super) async fn write_page(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<String>,
) -> HttpResponse {
    let name = path.into_inner();
    let c = ctx(&f, &req);
    if c.who.as_ref().map(|p| p.name.as_str()) != Some(name.as_str()) {
        return see_other(&format!("/auth/?rd={}", req.path()));
    }
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let main = page::editor(&c.m, &cx, &name, None);
    render(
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
    let c = ctx(&f, &req);
    if c.who.as_ref().map(|p| p.name.as_str()) != Some(name.as_str()) {
        return see_other(&format!("/auth/?rd={}", req.path()));
    }
    let (n, s) = (name.clone(), slug.clone());
    let Ok(a) = blocking(&f, move |f| f.store.article(&n, &s)).await else {
        return missing(f, req).await;
    };
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let main = page::editor(&c.m, &cx, &name, Some(&article_view(&f, &a)));
    render(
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
    save_article(f, req, path.into_inner(), None, form.into_inner()).await
}

pub(super) async fn republish(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<(String, String)>,
    form: web::Form<ArticleForm>,
) -> HttpResponse {
    let (name, slug) = path.into_inner();
    save_article(f, req, name, Some(slug), form.into_inner()).await
}
