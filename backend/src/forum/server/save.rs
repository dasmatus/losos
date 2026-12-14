use super::*;

pub(super) async fn save_article(
    f: web::Data<Forum>,
    req: HttpRequest,
    name: String,
    slug: Option<String>,
    form: ArticleForm,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    if who.name != name {
        return no_store(HttpResponse::Forbidden()).body("only your own blog");
    }
    let back_to = match &slug {
        Some(s) => format!("{}/edit", page::article_href(&name, s)),
        None => format!("{}/new", page::blog_href(&name)),
    };
    let result = blocking(&f, move |f| {
        let wanted = slug.or_else(|| Some(form.slug.trim().to_string()).filter(|s| !s.is_empty()));
        let (a, fresh) = f.store.publish(
            &who,
            wanted.as_deref(),
            &form.title,
            &form.summary,
            &form.body,
        )?;
        let kind = if fresh { "Create" } else { "Update" };
        if let Err(e) = announce(f, &who.name, |actor| actor.activity(kind, &a)) {
            tracing::warn!(error = %e, "the post was saved but not sent to followers");
        }
        Ok(a)
    })
    .await;
    match result {
        Ok(a) => back(&page::article_href(&name, &a.slug), Ok("saved")),
        Err(e) => back(&back_to, Err(e)),
    }
}

pub(super) async fn unpublish(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<(String, String)>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let (name, slug) = path.into_inner();
    let (n, s) = (name.clone(), slug.clone());
    let result = blocking(&f, move |f| {
        f.store.unpublish(&who, &n, &s)?;
        if let Err(e) = announce(f, &n, |actor| actor.delete(&s)) {
            tracing::warn!(error = %e, "the post was taken down but followers were not told");
        }
        Ok(())
    })
    .await;
    match result {
        Ok(()) => back(&page::blog_href(&name), Ok("removed")),
        Err(e) => back(&page::article_href(&name, &slug), Err(e)),
    }
}

pub(super) async fn comment(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<(String, String)>,
    form: web::Form<BodyForm>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let (name, slug) = path.into_inner();
    let url = format!(
        "{}{}",
        f.federating().unwrap_or_else(|| origin(&req)),
        page::article_href(&name, &slug)
    );
    let (n, s) = (name.clone(), slug.clone());
    let body = form.into_inner().body;
    let result = blocking(&f, move |f| {
        let a = f.store.article(&n, &s)?;
        f.store
            .comment(&who, &comment_ref(&n, &s), &a.title, &url, &body, None)
    })
    .await;
    let here = page::article_href(&name, &slug);
    match result {
        Ok((_, p)) => see_other(&format!("{here}#p{}", p.id)),
        Err(e) => back(&format!("{here}#comments"), Err(e)),
    }
}
