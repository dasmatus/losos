use super::{
    page, store, web, CategoryView, Error, Forms, Forum, Frames, Html, HttpRequest, HttpResponse,
    PostView, StatusCode, TopicView, Views,
};

/// The Forum's pages: categories, latest, a category, a topic.
pub(super) struct Board;

impl Board {
    pub(super) async fn index(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
        let c = Frames::ctx(&f, &req);
        let cats = match Forms::blocking(&f, |f| f.store.categories()).await {
            Ok(c) => c,
            Err(e) => {
                return Frames::no_store(HttpResponse::InternalServerError()).body(e.to_string())
            }
        };
        let views: Vec<CategoryView> = cats.iter().map(Views::category_view).collect();
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let main = page::Views::index(&c.m, &cx, &views);
        Frames::render(
            &f,
            &req,
            &c,
            &c.m.t("forum.title"),
            "forum",
            StatusCode::OK,
            main,
        )
        .await
    }

    pub(super) async fn latest(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
        let c = Frames::ctx(&f, &req);
        let page_n = Views::page_number(&req);
        let Ok((cats, topics)) = Forms::blocking(&f, move |f| {
            Ok((f.store.categories()?, f.store.latest(page_n)?))
        })
        .await
        else {
            return Frames::no_store(HttpResponse::InternalServerError()).finish();
        };
        let more = topics.len() == store::Limit::Page.size();
        let views: Vec<TopicView> = topics
            .iter()
            .map(|t| Views::topic_view(&f, t, &cats))
            .collect();
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let main = page::Views::latest(&c.m, &cx, &views, page_n, more);
        Frames::render(
            &f,
            &req,
            &c,
            &c.m.t("forum.latest"),
            "forum",
            StatusCode::OK,
            main,
        )
        .await
    }

    pub(super) async fn category(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        let slug = path.into_inner();
        let c = Frames::ctx(&f, &req);
        let page_n = Views::page_number(&req);
        let s = slug.clone();
        let found = Forms::blocking(&f, move |f| {
            let cat = f.store.category(&s)?;
            if cat.kind == "channel" {
                Ok((cat, Vec::new(), f.store.messages(&s, None, 100)?))
            } else {
                Ok((cat, f.store.topics(&s, page_n)?, Vec::new()))
            }
        })
        .await;
        let Ok((cat, topics, messages)) = found else {
            return Views::missing(f, req).await;
        };
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let view = Views::category_view(&cat);
        let main = if cat.kind == "channel" {
            let msgs: Vec<PostView> = messages.iter().map(|p| Views::post_view(&f, p)).collect();
            page::Views::channel(&c.m, &cx, &view, &msgs)
        } else {
            let all = [cat.clone()];
            let ts: Vec<TopicView> = topics
                .iter()
                .map(|t| Views::topic_view(&f, t, &all))
                .collect();
            page::Views::category(
                &c.m,
                &cx,
                &view,
                &ts,
                page_n,
                topics.len() == store::Limit::Page.size(),
            )
        };
        Frames::render(&f, &req, &c, &cat.name, "forum", StatusCode::OK, main).await
    }

    /// `GET /forum/c/<slug>/messages?after=<id>`: the newer messages of a
    /// channel as `<li>`s, for live.js.
    pub(super) async fn channel_fragment(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        let slug = path.into_inner();
        let after = url::form_urlencoded::parse(req.query_string().as_bytes())
            .find(|(k, _)| k == "after")
            .and_then(|(_, v)| v.parse::<i64>().ok());
        let c = Frames::ctx(&f, &req);
        let s = slug.clone();
        let Ok(msgs) = Forms::blocking(&f, move |f| f.store.messages(&s, after, 100)).await else {
            return Frames::no_store(HttpResponse::NotFound()).finish();
        };
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let mut out = Html::new();
        for p in &msgs {
            out.push(page::Views::message(&cx, &Views::post_view(&f, p), &slug));
        }
        Frames::no_store(HttpResponse::Ok())
            .content_type("text/html; charset=utf-8")
            .body(out.into_string())
    }

    pub(super) async fn topic(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<i64>,
    ) -> HttpResponse {
        let id = path.into_inner();
        let c = Frames::ctx(&f, &req);
        let page_n = Views::page_number(&req);
        let found = Forms::blocking(&f, move |f| {
            let t = f.store.topic(id)?;
            if t.reference
                .as_deref()
                .is_some_and(|r| r.starts_with("channel:"))
            {
                return Err(Error::NotFound);
            }
            Ok((f.store.categories()?, t, f.store.posts(id, page_n)?))
        })
        .await;
        let Ok((cats, t, posts)) = found else {
            return Views::missing(f, req).await;
        };
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let more = posts.len() == store::Limit::Page.size();
        let views: Vec<PostView> = posts.iter().map(|p| Views::post_view(&f, p)).collect();
        let main = page::Views::topic(
            &c.m,
            &cx,
            &Views::topic_view(&f, &t, &cats),
            &views,
            page_n,
            more,
        );
        Frames::render(&f, &req, &c, &t.title, "forum", StatusCode::OK, main).await
    }
}
