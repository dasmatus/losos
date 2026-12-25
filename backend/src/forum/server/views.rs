use super::{
    page, store, web, Article, ArticleView, CategoryView, Forum, Frames, HttpRequest, HttpResponse,
    Post, PostView, Query, StatusCode, Topic, TopicView,
};
use losos_forum_core::times::Times;

/// Store records turned into what a page draws.
pub(super) struct Views;

impl Views {
    pub(super) fn label(f: &Forum, name: &str) -> String {
        f.store.display(name).unwrap_or_else(|_| name.to_string())
    }

    pub(super) fn post_view(f: &Forum, p: &Post) -> PostView {
        PostView::build()
            .id(p.id())
            .author(p.author().clone())
            .author_label(if p.remote().is_some() {
                p.author().clone()
            } else {
                Views::label(f, p.author())
            })
            .html(p.html().clone())
            .body(p.body().clone())
            .when(Times::page(p.created()))
            .edited(p.edited().is_some())
            .remote(p.remote().is_some())
            .done()
    }

    pub(super) fn topic_view(f: &Forum, t: &Topic, names: &[store::Category]) -> TopicView {
        TopicView::build()
            .id(t.id())
            .category(t.category().clone())
            .category_name(t.category_name(names))
            .title(t.title().clone())
            .author(Views::label(f, t.author()))
            .when(Times::page(t.bumped()))
            .replies(t.replies())
            .pinned(t.pinned())
            .locked(t.locked())
            .url(t.url().clone())
            .done()
    }

    pub(super) fn category_view(c: &store::Category) -> CategoryView {
        CategoryView::build()
            .slug(c.slug().clone())
            .name(c.name().clone())
            .description(c.description().clone())
            .kind(c.kind().clone())
            .topics(c.topics())
            .posts(c.posts())
            .last(c.last().as_ref().map(|l| {
                (
                    l.topic(),
                    l.title().clone(),
                    l.author().clone(),
                    Times::page(l.at()),
                )
            }))
            .done()
    }

    pub(super) fn article_view(f: &Forum, a: &Article) -> ArticleView {
        ArticleView::build()
            .author(a.author().clone())
            .author_label(Views::label(f, a.author()))
            .slug(a.slug().clone())
            .title(a.title().clone())
            .summary(a.summary().clone())
            .html(a.html().clone())
            .body(a.body().clone())
            .when(Times::page(a.published()))
            .updated(a.updated().map(Times::page))
            .done()
    }

    pub(super) fn page_number(req: &HttpRequest) -> usize {
        Query::page(req.query_string())
    }

    pub(super) async fn missing(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
        let c = Frames::ctx(&f, &req);
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.set_closed(closed.as_deref());
        let main = page::Views::missing(c.m(), &cx);
        Frames::render(
            &f,
            &req,
            &c,
            &c.m().t("forum.missing.title"),
            "forum",
            StatusCode::NOT_FOUND,
            main,
        )
        .await
    }
}
