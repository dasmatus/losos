use super::{
    ap, header, page, store, web, Actor, ArticleView, Error, Forms, Forum, Frames, HttpRequest,
    HttpResponse, Requests, SignInName, StatusCode, Value, Views,
};
use losos_forum_core::{feed::Feed, request::Origins, times::Times};

// ── The blogs ─────────────────────────────────────────────────────────────

/// The list of blogs, each blog and its feed.
pub(super) struct Blogs;

impl Blogs {
    pub(super) async fn blogs(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
        let c = Frames::ctx(&f, &req);
        let Ok(people) = Forms::blocking(&f, |f| f.store.bloggers()).await else {
            return Frames::no_store(HttpResponse::InternalServerError()).finish();
        };
        let rows: Vec<(String, String, i64, String)> = people
            .into_iter()
            .map(|(name, n, at)| (name.clone(), Views::label(&f, &name), n, Times::page(at)))
            .collect();
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let main = page::Views::blogs(&c.m, &cx, &rows);
        Frames::render(
            &f,
            &req,
            &c,
            &c.m.t("blog.title"),
            "blog",
            StatusCode::OK,
            main,
        )
        .await
    }

    pub(super) fn activity_json(v: &Value) -> HttpResponse {
        HttpResponse::Ok()
            .content_type(ap::Vocabulary::ActivityJson.text())
            .insert_header((header::VARY, "Accept"))
            .insert_header(("access-control-allow-origin", "*"))
            .body(v.to_string())
    }

    /// The origin this request reached the box by, for addresses in what the
    /// box hands out when it does not federate.
    pub(super) fn origin(req: &HttpRequest) -> String {
        Origins::reached(
            Requests::header(req, "x-losos-proto"),
            Requests::header(req, "host"),
        )
    }

    pub(super) async fn blog(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        let name = path.into_inner();
        if !SignInName::is_ok(&name) {
            return Views::missing(f, req).await;
        }
        if ap::Vocabulary::wanted(Requests::header(&req, "accept")) {
            let Some(origin) = f.federating() else {
                return HttpResponse::NotFound().finish();
            };
            let n = name.clone();
            let found = Forms::blocking(&f, move |f| {
                if !f.store.known(&n)? {
                    return Err(Error::NotFound);
                }
                let (public, _) = f.store.keys(&n, || ap::Keys::make(&mut rand::rng()))?;
                Ok((f.store.display(&n)?, public))
            })
            .await;
            return match found {
                Ok((display, public)) => Blogs::activity_json(
                    &Actor {
                        origin: &origin,
                        name: &name,
                    }
                    .document(&display, &public),
                ),
                Err(_) => HttpResponse::NotFound().finish(),
            };
        }
        let c = Frames::ctx(&f, &req);
        let page_n = Views::page_number(&req);
        let n = name.clone();
        let Ok((known, articles)) = Forms::blocking(&f, move |f| {
            Ok((f.store.known(&n)?, f.store.articles(&n, page_n)?))
        })
        .await
        else {
            return Views::missing(f, req).await;
        };
        if !known && articles.is_empty() {
            return Views::missing(f, req).await;
        }
        let handle = f
            .federating()
            .and(f.public_host())
            .map(|host| ap::WebFinger::handle(&name, &host));
        let views: Vec<ArticleView> = articles
            .iter()
            .map(|a| Views::article_view(&f, a))
            .collect();
        let closed = Frames::closed_text(&c);
        let mut cx = c.context();
        cx.closed = closed.as_deref();
        let shown = Views::label(&f, &name);
        let blog = page::BlogPage {
            name: &name,
            label: &shown,
            articles: &views,
            handle: handle.as_deref(),
            page: page_n,
            more: store::Limit::fills_page(articles.len()),
        };
        let main = page::Views::blog(&c.m, &cx, &blog);
        Frames::render(&f, &req, &c, &shown, "blog", StatusCode::OK, main).await
    }

    /// An Atom feed of one blog, for readers that are not on the fediverse.
    pub(super) async fn feed(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        let name = path.into_inner();
        let n = name.clone();
        let Ok((display, articles)) = Forms::blocking(&f, move |f| {
            Ok((f.store.display(&n)?, f.store.articles(&n, 0)?))
        })
        .await
        else {
            return HttpResponse::NotFound().finish();
        };
        if articles.is_empty() {
            return HttpResponse::NotFound().finish();
        }
        let base = f.federating().unwrap_or_else(|| Blogs::origin(&req));
        let feed = Feed {
            blog: Actor {
                origin: &base,
                name: &name,
            },
            display: &display,
            articles: &articles,
        };
        HttpResponse::Ok()
            .content_type("application/atom+xml; charset=utf-8")
            .body(feed.atom(losos_page::html::escape))
    }
}
