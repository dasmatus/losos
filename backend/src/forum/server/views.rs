use super::*;

pub(super) fn when(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        .unwrap_or_default()
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

pub(super) fn label(f: &Forum, name: &str) -> String {
    f.store.display(name).unwrap_or_else(|_| name.to_string())
}

pub(super) fn post_view(f: &Forum, p: &Post) -> PostView {
    PostView {
        id: p.id,
        author: p.author.clone(),
        author_label: if p.remote.is_some() {
            p.author.clone()
        } else {
            label(f, &p.author)
        },
        html: p.html.clone(),
        body: p.body.clone(),
        when: when(p.created),
        edited: p.edited.is_some(),
        remote: p.remote.is_some(),
    }
}

pub(super) fn topic_view(f: &Forum, t: &Topic, names: &[store::Category]) -> TopicView {
    TopicView {
        id: t.id,
        category: t.category.clone(),
        category_name: names
            .iter()
            .find(|c| c.slug == t.category)
            .map_or_else(|| t.category.clone(), |c| c.name.clone()),
        title: t.title.clone(),
        author: label(f, &t.author),
        when: when(t.bumped),
        replies: t.replies,
        pinned: t.pinned,
        locked: t.locked,
        url: t.url.clone(),
    }
}

pub(super) fn category_view(c: &store::Category) -> CategoryView {
    CategoryView {
        slug: c.slug.clone(),
        name: c.name.clone(),
        description: c.description.clone(),
        kind: c.kind.clone(),
        topics: c.topics,
        posts: c.posts,
        last: c
            .last
            .as_ref()
            .map(|l| (l.topic, l.title.clone(), l.author.clone(), when(l.at))),
    }
}

pub(super) fn article_view(f: &Forum, a: &Article) -> ArticleView {
    ArticleView {
        author: a.author.clone(),
        author_label: label(f, &a.author),
        slug: a.slug.clone(),
        title: a.title.clone(),
        summary: a.summary.clone(),
        html: a.html.clone(),
        body: a.body.clone(),
        when: when(a.published),
        updated: a.updated.map(when),
    }
}

pub(super) fn page_number(req: &HttpRequest) -> usize {
    url::form_urlencoded::parse(req.query_string().as_bytes())
        .find(|(k, _)| k == "page")
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(10_000)
}

pub(super) async fn missing(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
    let c = ctx(&f, &req);
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let main = page::missing(&c.m, &cx);
    render(
        &f,
        &req,
        &c,
        &c.m.t("forum.missing.title"),
        "forum",
        StatusCode::NOT_FOUND,
        main,
    )
    .await
}
