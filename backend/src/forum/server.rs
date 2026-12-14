//! The HTTP side of LosOS Forum and the blogs, on the Unix socket only
//! nginx's group may open (modules/forum.nix).
//!
//! * `/forum/…` and `/blog/…`: the pages ([`losos_page::forum`]) and the
//!   forms they post. A form that changes something answers 303 back to a
//!   page, so a reload never posts twice.
//! * `/blog/<name>` and `/blog/<name>/<slug>` with an ActivityPub `Accept`,
//!   `/blog/<name>/{inbox,outbox,followers}` and `/.well-known/webfinger`:
//!   the blogs on the fediverse ([`super::activitypub`]).
//! * `/api/forum/…`: the same as JSON for the admin UI and other apps, the
//!   blogs' comment contract among it (`GET`/`POST /api/forum/comments`).
//!
//! Who is asking comes from nginx: `X-Losos-Forum-User`, `-Name` and
//! `-Groups`, empty for a visitor, whatever the client sent. A form is
//! refused when the browser says another site sent it.

use super::activitypub::{self as ap, Actor, Net};
use super::store::{self, Article, Error, Person, Post, Store, Topic};
use super::Gate;
use crate::logs::lososd::{Answer, Lososd};
use actix_web::http::{header, StatusCode};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_page::forum::{
    self as page, ArticleView, CategoryView, Context, PostView, TopicView, Viewer,
};
use losos_page::html::Html;
use losos_page::i18n::{Locale, Messages};
use losos_page::nav::{self, Me};
use losos_page::shell::{self, Assets, Frame, Person as ShellPerson, Prefs};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

/// LosOS Login's administrators (crate::people::ADMINS).
const ADMINS: &str = crate::people::ADMINS;

/// The headers nginx sets on every request it sends here.
pub const USER: &str = "x-losos-forum-user";
pub const NAME: &str = "x-losos-forum-name";
pub const GROUPS: &str = "x-losos-forum-groups";

/// The live channel's script: asks for newer messages and adds them.
const LIVE_JS: &str = include_str!("live.js");

pub type GateFn = Box<dyn Fn() -> Gate + Send + Sync>;

/// Everything the service knows at start.
pub struct Forum {
    pub store: Store,
    /// The built admin UI: its stylesheet and its catalogue.
    pub ui_dir: Option<PathBuf>,
    pub gate: GateFn,
    /// The name an edge routes to this box (`losos.edgeGateway.hostname`).
    pub tunnel_name: Option<String>,
    /// The owner's own domains, a JSON list lososd keeps.
    pub public_names: Option<PathBuf>,
    pub net: Box<dyn Net>,
    pub lososd: Option<Lososd>,
    /// The sidebar has Office.
    pub office: bool,
}

fn header<'a>(req: &'a HttpRequest, name: &str) -> &'a str {
    req.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map_or("", str::trim)
}

/// A sign-in name: what LosOS Login and the people file allow.
fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
        })
        && name.as_bytes()[0].is_ascii_lowercase()
}

impl Forum {
    /// The person nginx named, remembered with the name they go by.
    fn person(&self, req: &HttpRequest) -> Option<Person> {
        let name = header(req, USER);
        if !name_ok(name) {
            return None;
        }
        let display = header(req, NAME);
        let _ = self.store.saw(name, display);
        Some(Person {
            name: name.to_string(),
            admin: header(req, GROUPS).split(',').any(|g| g.trim() == ADMINS),
        })
    }

    fn gate(&self) -> Gate {
        (self.gate)()
    }

    /// The box's public name, which the fediverse knows it by: the owner's
    /// first own domain, else the name its edge routes to it.
    #[must_use]
    pub fn public_host(&self) -> Option<String> {
        let own = self
            .public_names
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice::<Vec<String>>(&b).ok())
            .and_then(|names| names.into_iter().next());
        own.or_else(|| self.tunnel_name.clone()).filter(|h| {
            !h.is_empty()
                && h.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'))
        })
    }

    /// Whether posts go out to the fediverse now.
    fn federating(&self) -> Option<String> {
        self.gate()
            .open
            .then(|| self.public_host())
            .flatten()
            .map(|h| format!("https://{h}"))
    }

    fn ui_file(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.ui_dir.as_ref()?.join(name)).ok()
    }

    fn messages(&self, locale: Locale) -> Messages {
        for l in [locale, Locale::En] {
            if let Some(bytes) = self.ui_file(&format!("basic/messages.{}.json", l.code())) {
                return Messages::parse(l, &bytes);
            }
        }
        Messages::from_pairs(locale, &[])
    }

    fn assets(&self) -> Assets {
        self.ui_file("index.html")
            .map(|b| Assets::from_index(&String::from_utf8_lossy(&b)))
            .unwrap_or_default()
    }
}

// ── Page plumbing ─────────────────────────────────────────────────────────

/// The parts of a page every handler needs.
struct Ctx {
    m: Messages,
    prefs: Prefs,
    assets: Assets,
    here: String,
    who: Option<Person>,
    gate: Gate,
    flash: Option<(&'static str, String)>,
}

impl Ctx {
    fn context(&self) -> Context<'_> {
        Context {
            viewer: Viewer {
                name: self.who.as_ref().map(|p| p.name.clone()),
                admin: self.who.as_ref().is_some_and(|p| p.admin),
            },
            closed: None,
            sign_in: Some(format!("/auth/?rd={}", self.here)),
            flash: self.flash.clone(),
        }
    }
}

fn ctx(f: &Forum, req: &HttpRequest) -> Ctx {
    let prefs = Prefs::parse(header(req, "x-losos-basic-prefs"));
    let locale = prefs
        .lang
        .unwrap_or_else(|| Locale::from_accept_language(header(req, "accept-language")));
    let m = f.messages(locale);
    let q = req.query_string();
    let mut flash = None;
    for (k, v) in url::form_urlencoded::parse(q.as_bytes()) {
        match &*k {
            "done" if matches!(&*v, "saved" | "removed") => {
                flash = Some(("ok", m.t(&format!("forum.done.{v}"))));
            }
            "failed" => {
                let detail: String = v.chars().filter(|c| !c.is_control()).take(300).collect();
                flash = Some(("crit", m.tv("forum.failed", &[("detail", detail.into())])));
            }
            _ => {}
        }
    }
    Ctx {
        m,
        prefs,
        assets: f.assets(),
        here: req.path().to_string(),
        who: f.person(req),
        gate: f.gate(),
        flash,
    }
}

fn closed_text(c: &Ctx) -> Option<String> {
    c.gate
        .reason
        .as_ref()
        .filter(|_| !c.gate.open)
        .map(|r| c.m.t(&format!("forum.gate.{r}")))
}

fn no_store(mut b: actix_web::HttpResponseBuilder) -> actix_web::HttpResponseBuilder {
    b.insert_header((header::CACHE_CONTROL, "no-store"))
        .insert_header(("x-content-type-options", "nosniff"));
    b
}

/// The frame around a page: the admin UI's sidebar for a person of the
/// box, the top bar alone for a visitor.
async fn render(
    f: &web::Data<Forum>,
    req: &HttpRequest,
    c: &Ctx,
    title: &str,
    page_name: &str,
    status: StatusCode,
    main: Html,
) -> HttpResponse {
    let (me, pins) = match (&c.who, f.lososd.clone()) {
        (Some(p), Some(lososd)) => {
            let headers = [
                ("Remote-User", p.name.clone()),
                ("Remote-Groups", header(req, GROUPS).to_string()),
                ("X-Real-IP", header(req, "x-real-ip").to_string()),
            ];
            let asked = web::block(move || {
                let h: Vec<(&str, String)> = headers.iter().map(|(k, v)| (*k, v.clone())).collect();
                let me = lososd.get("/api/me", &h);
                let pins = matches!(me, Answer::Json(_)).then(|| lososd.get("/api/pins", &h));
                (me, pins)
            })
            .await;
            match asked {
                Ok((Answer::Json(v), pins)) => (
                    Some(Me::from_json(&v)),
                    pins.and_then(|p| match p {
                        Answer::Json(p) => Some(nav::pins(&p, &c.m)),
                        _ => None,
                    }),
                ),
                other => {
                    tracing::info!(answer = ?other.map(|(me, _)| me), "lososd did not say who this is; drawing a plain sidebar");
                    (
                        Some(Me {
                            name: Some(p.name.clone()),
                            admin: p.admin,
                            ..Me::default()
                        }),
                        None,
                    )
                }
            }
        }
        (Some(p), None) => (
            Some(Me {
                name: Some(p.name.clone()),
                admin: p.admin,
                ..Me::default()
            }),
            None,
        ),
        (None, _) => (None, None),
    };
    let nav_entries = me
        .as_ref()
        .map(|me| {
            spa_links(nav::nav(
                me,
                &c.m,
                c.here.trim_end_matches('/'),
                f.office && !me.locked,
            ))
        })
        .unwrap_or_default();
    let person: Option<ShellPerson> = me.as_ref().map(|me| me.person(&c.m));
    let pins = pins.map(spa_links);
    let full_title = format!("{title} · LosOS");
    let frame = Frame {
        m: &c.m,
        assets: &c.assets,
        prefs: &c.prefs,
        here: &c.here,
        title: &full_title,
        person: person.as_ref(),
        nav: &nav_entries,
        tabs: nav::TABS,
        rail_moved: false,
        refresh: None,
        pins: pins.as_deref(),
        page: Some(page_name),
    };
    no_store(HttpResponse::build(status))
        .content_type("text/html; charset=utf-8")
        .body(shell::page(&frame, main).into_string())
}

/// The sidebar's links as the script pages' addresses: a person reading
/// the Forum with JavaScript goes back to the admin UI itself, and one
/// without is sent on to /basic/ by that page.
fn spa_links(entries: Vec<shell::NavEntry>) -> Vec<shell::NavEntry> {
    entries
        .into_iter()
        .map(|mut e| {
            let strip = |h: &mut Option<String>| {
                if let Some(rest) = h.as_deref().and_then(|v| v.strip_prefix(shell::BASE)) {
                    *h = Some(if rest.is_empty() {
                        "/".to_string()
                    } else {
                        rest.to_string()
                    });
                }
            };
            strip(&mut e.href);
            strip(&mut e.rail_href);
            e.children = spa_links(e.children);
            e
        })
        .collect()
}

fn when(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        .unwrap_or_default()
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

fn label(f: &Forum, name: &str) -> String {
    f.store.display(name).unwrap_or_else(|_| name.to_string())
}

fn post_view(f: &Forum, p: &Post) -> PostView {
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

fn topic_view(f: &Forum, t: &Topic, names: &[store::Category]) -> TopicView {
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

fn category_view(c: &store::Category) -> CategoryView {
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

fn article_view(f: &Forum, a: &Article) -> ArticleView {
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

fn page_number(req: &HttpRequest) -> usize {
    url::form_urlencoded::parse(req.query_string().as_bytes())
        .find(|(k, _)| k == "page")
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(10_000)
}

async fn missing(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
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

// ── Forms ─────────────────────────────────────────────────────────────────

/// Whether the browser says another site sent this form (`Sec-Fetch-Site`,
/// or an `Origin` that is not this host). Sign-in cookies ride along on
/// such a request, so it is refused before anything changes.
#[must_use]
pub fn cross_site(req: &HttpRequest) -> bool {
    match header(req, "sec-fetch-site") {
        "" | "same-origin" | "none" => {}
        _ => return true,
    }
    let origin = header(req, "origin");
    if origin.is_empty() || origin == "null" {
        return origin == "null";
    }
    let host = header(req, "host");
    url::Url::parse(origin)
        .ok()
        .and_then(|u| {
            let h = u.host_str()?.to_string();
            Some(match u.port() {
                Some(p) => format!("{h}:{p}"),
                None => h,
            })
        })
        .is_none_or(|o| !o.eq_ignore_ascii_case(host))
}

/// Who may write now, or the answer that says why not.
fn writer(f: &Forum, req: &HttpRequest) -> Result<Person, Box<HttpResponse>> {
    if cross_site(req) {
        return Err(Box::new(
            no_store(HttpResponse::Forbidden()).body("cross-site form refused"),
        ));
    }
    let Some(who) = f.person(req) else {
        return Err(Box::new(see_other(&format!("/auth/?rd={}", req.path()))));
    };
    let gate = f.gate();
    if !gate.open {
        return Err(Box::new(no_store(HttpResponse::Conflict()).json(json!({
            "error": "the box's connection does not allow writing",
            "reason": gate.reason,
        }))));
    }
    Ok(who)
}

fn see_other(to: &str) -> HttpResponse {
    no_store(HttpResponse::SeeOther())
        .insert_header((header::LOCATION, to.to_string()))
        .finish()
}

/// Back to `to` with the outcome for the page to show.
fn back(to: &str, result: Result<&str, Error>) -> HttpResponse {
    let (path, anchor) = to.split_once('#').map_or((to, ""), |(p, a)| (p, a));
    let q = match result {
        Ok(done) => format!("done={done}"),
        Err(e) => format!(
            "failed={}",
            url::form_urlencoded::byte_serialize(e.to_string().as_bytes()).collect::<String>()
        ),
    };
    let anchor = if anchor.is_empty() {
        String::new()
    } else {
        format!("#{anchor}")
    };
    see_other(&format!("{path}?{q}{anchor}"))
}

#[derive(Deserialize)]
struct BodyForm {
    body: String,
}

#[derive(Deserialize)]
struct TopicForm {
    title: String,
    body: String,
}

#[derive(Deserialize)]
struct CategoryForm {
    slug: String,
    name: String,
    #[serde(default)]
    description: String,
    kind: String,
}

#[derive(Deserialize)]
struct ModerateForm {
    pinned: Option<String>,
    locked: Option<String>,
}

#[derive(Deserialize)]
struct ArticleForm {
    title: String,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    summary: String,
    body: String,
}

/// Runs blocking store work off the request threads.
async fn blocking<T: Send + 'static>(
    f: &web::Data<Forum>,
    work: impl FnOnce(&Forum) -> store::Result<T> + Send + 'static,
) -> store::Result<T> {
    let f = Arc::clone(f);
    web::block(move || work(&f))
        .await
        .unwrap_or_else(|e| Err(Error::Store(e.to_string())))
}

// ── The routes ────────────────────────────────────────────────────────────

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/forum", web::get().to(|| async { see_other("/forum/") }))
        .route("/forum/", web::get().to(index))
        .route("/forum/live.js", web::get().to(live_js))
        .route("/forum/latest", web::get().to(latest))
        .route("/forum/categories", web::post().to(add_category))
        .route("/forum/c/{slug}", web::get().to(category))
        .route("/forum/c/{slug}/topics", web::post().to(start_topic))
        .route("/forum/c/{slug}/messages", web::get().to(channel_fragment))
        .route("/forum/c/{slug}/messages", web::post().to(say))
        .route(
            "/forum/c/{slug}/posts/{post}/delete",
            web::post().to(delete_message),
        )
        .route("/forum/t/{id}", web::get().to(topic))
        .route("/forum/t/{id}/replies", web::post().to(reply))
        .route("/forum/t/{id}/moderate", web::post().to(moderate))
        .route("/forum/t/{id}/posts/{post}/edit", web::post().to(edit_post))
        .route(
            "/forum/t/{id}/posts/{post}/delete",
            web::post().to(delete_post),
        )
        .route("/blog", web::get().to(|| async { see_other("/blog/") }))
        .route("/blog/", web::get().to(blogs))
        .route("/blog/{name}", web::get().to(blog))
        .route("/blog/{name}/feed.xml", web::get().to(feed))
        .route("/blog/{name}/outbox", web::get().to(outbox))
        .route("/blog/{name}/followers", web::get().to(followers))
        .route("/blog/{name}/inbox", web::post().to(inbox))
        .route("/blog/{name}/new", web::get().to(write_page))
        .route("/blog/{name}/new", web::post().to(publish))
        .route("/blog/{name}/{slug}", web::get().to(article))
        .route("/blog/{name}/{slug}/edit", web::get().to(edit_page))
        .route("/blog/{name}/{slug}/edit", web::post().to(republish))
        .route("/blog/{name}/{slug}/delete", web::post().to(unpublish))
        .route("/blog/{name}/{slug}/comments", web::post().to(comment))
        .route("/.well-known/webfinger", web::get().to(webfinger))
        .route("/api/forum/status", web::get().to(api_status))
        .route("/api/forum/categories", web::get().to(api_categories))
        .route("/api/forum/c/{slug}", web::get().to(api_category))
        .route("/api/forum/t/{id}", web::get().to(api_topic))
        .route("/api/forum/topics", web::post().to(api_start_topic))
        .route("/api/forum/t/{id}/replies", web::post().to(api_reply))
        .route("/api/forum/comments", web::get().to(api_comments))
        .route("/api/forum/comments", web::post().to(api_comment))
        .route("/health", web::get().to(|| async { "ok" }))
        .default_service(web::to(missing));
}

async fn live_js() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/javascript; charset=utf-8")
        .insert_header((header::CACHE_CONTROL, "public, max-age=3600"))
        .body(LIVE_JS)
}

async fn index(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
    let c = ctx(&f, &req);
    let cats = match blocking(&f, |f| f.store.categories()).await {
        Ok(c) => c,
        Err(e) => return no_store(HttpResponse::InternalServerError()).body(e.to_string()),
    };
    let views: Vec<CategoryView> = cats.iter().map(category_view).collect();
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let main = page::index(&c.m, &cx, &views);
    render(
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

async fn latest(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
    let c = ctx(&f, &req);
    let page_n = page_number(&req);
    let Ok((cats, topics)) = blocking(&f, move |f| {
        Ok((f.store.categories()?, f.store.latest(page_n)?))
    })
    .await
    else {
        return no_store(HttpResponse::InternalServerError()).finish();
    };
    let more = topics.len() == store::PAGE;
    let views: Vec<TopicView> = topics.iter().map(|t| topic_view(&f, t, &cats)).collect();
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let main = page::latest(&c.m, &cx, &views, page_n, more);
    render(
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

async fn category(f: web::Data<Forum>, req: HttpRequest, path: web::Path<String>) -> HttpResponse {
    let slug = path.into_inner();
    let c = ctx(&f, &req);
    let page_n = page_number(&req);
    let s = slug.clone();
    let found = blocking(&f, move |f| {
        let cat = f.store.category(&s)?;
        if cat.kind == "channel" {
            Ok((cat, Vec::new(), f.store.messages(&s, None, 100)?))
        } else {
            Ok((cat, f.store.topics(&s, page_n)?, Vec::new()))
        }
    })
    .await;
    let Ok((cat, topics, messages)) = found else {
        return missing(f, req).await;
    };
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let view = category_view(&cat);
    let main = if cat.kind == "channel" {
        let msgs: Vec<PostView> = messages.iter().map(|p| post_view(&f, p)).collect();
        page::channel(&c.m, &cx, &view, &msgs)
    } else {
        let all = [cat.clone()];
        let ts: Vec<TopicView> = topics.iter().map(|t| topic_view(&f, t, &all)).collect();
        page::category(&c.m, &cx, &view, &ts, page_n, topics.len() == store::PAGE)
    };
    render(&f, &req, &c, &cat.name, "forum", StatusCode::OK, main).await
}

/// `GET /forum/c/<slug>/messages?after=<id>`: the newer messages of a
/// channel as `<li>`s, for live.js.
async fn channel_fragment(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<String>,
) -> HttpResponse {
    let slug = path.into_inner();
    let after = url::form_urlencoded::parse(req.query_string().as_bytes())
        .find(|(k, _)| k == "after")
        .and_then(|(_, v)| v.parse::<i64>().ok());
    let c = ctx(&f, &req);
    let s = slug.clone();
    let Ok(msgs) = blocking(&f, move |f| f.store.messages(&s, after, 100)).await else {
        return no_store(HttpResponse::NotFound()).finish();
    };
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let mut out = Html::new();
    for p in &msgs {
        out.push(page::message(&cx, &post_view(&f, p), &slug));
    }
    no_store(HttpResponse::Ok())
        .content_type("text/html; charset=utf-8")
        .body(out.into_string())
}

async fn topic(f: web::Data<Forum>, req: HttpRequest, path: web::Path<i64>) -> HttpResponse {
    let id = path.into_inner();
    let c = ctx(&f, &req);
    let page_n = page_number(&req);
    let found = blocking(&f, move |f| {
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
        return missing(f, req).await;
    };
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let more = posts.len() == store::PAGE;
    let views: Vec<PostView> = posts.iter().map(|p| post_view(&f, p)).collect();
    let main = page::topic(&c.m, &cx, &topic_view(&f, &t, &cats), &views, page_n, more);
    render(&f, &req, &c, &t.title, "forum", StatusCode::OK, main).await
}

async fn add_category(
    f: web::Data<Forum>,
    req: HttpRequest,
    form: web::Form<CategoryForm>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let form = form.into_inner();
    match blocking(&f, move |f| {
        f.store
            .add_category(&who, &form.slug, &form.name, &form.description, &form.kind)
    })
    .await
    {
        Ok(cat) => see_other(&page::category_href(&cat.slug)),
        Err(e) => back("/forum/", Err(e)),
    }
}

async fn start_topic(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<String>,
    form: web::Form<TopicForm>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let slug = path.into_inner();
    let form = form.into_inner();
    let s = slug.clone();
    match blocking(&f, move |f| {
        f.store.start_topic(&who, &s, &form.title, &form.body)
    })
    .await
    {
        Ok(t) => see_other(&page::topic_href(t.id)),
        Err(e) => back(&page::category_href(&slug), Err(e)),
    }
}

async fn say(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<String>,
    form: web::Form<BodyForm>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let slug = path.into_inner();
    let s = slug.clone();
    let body = form.into_inner().body;
    match blocking(&f, move |f| f.store.say(&who, &s, &body)).await {
        Ok(p) => see_other(&format!("{}#p{}", page::category_href(&slug), p.id)),
        Err(e) => back(&page::category_href(&slug), Err(e)),
    }
}

async fn delete_message(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<(String, i64)>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let (slug, post) = path.into_inner();
    let result = blocking(&f, move |f| f.store.delete_post(&who, post)).await;
    back(&page::category_href(&slug), result.map(|_| "removed"))
}

async fn reply(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<i64>,
    form: web::Form<BodyForm>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let id = path.into_inner();
    let body = form.into_inner().body;
    match blocking(&f, move |f| {
        let p = f.store.reply(&who, id, &body)?;
        let count = f.store.topic(id)?.replies + 1;
        Ok((p, count))
    })
    .await
    {
        Ok((p, count)) => {
            let last = (usize::try_from(count).unwrap_or(1).saturating_sub(1)) / store::PAGE;
            let page_q = if last == 0 {
                String::new()
            } else {
                format!("?page={last}")
            };
            see_other(&format!("{}{page_q}#p{}", page::topic_href(id), p.id))
        }
        Err(e) => back(&page::topic_href(id), Err(e)),
    }
}

async fn moderate(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<i64>,
    form: web::Form<ModerateForm>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let id = path.into_inner();
    let form = form.into_inner();
    let flag = |v: Option<String>| v.map(|v| v == "1");
    let result = blocking(&f, move |f| {
        f.store
            .moderate(&who, id, flag(form.pinned), flag(form.locked))
    })
    .await;
    back(&page::topic_href(id), result.map(|_| "saved"))
}

async fn edit_post(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<(i64, i64)>,
    form: web::Form<BodyForm>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let (id, post) = path.into_inner();
    let body = form.into_inner().body;
    let result = blocking(&f, move |f| f.store.edit(&who, post, &body)).await;
    back(
        &format!("{}#p{post}", page::topic_href(id)),
        result.map(|_| "saved"),
    )
}

async fn delete_post(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<(i64, i64)>,
) -> HttpResponse {
    let who = match writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let (id, post) = path.into_inner();
    let result = blocking(&f, move |f| {
        f.store.delete_post(&who, post)?;
        Ok(f.store.topic(id).is_ok())
    })
    .await;
    match result {
        Ok(true) => back(&page::topic_href(id), Ok("removed")),
        Ok(false) => back("/forum/", Ok("removed")),
        Err(e) => back(&page::topic_href(id), Err(e)),
    }
}

// ── The blogs ─────────────────────────────────────────────────────────────

async fn blogs(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
    let c = ctx(&f, &req);
    let Ok(people) = blocking(&f, |f| f.store.bloggers()).await else {
        return no_store(HttpResponse::InternalServerError()).finish();
    };
    let rows: Vec<(String, String, i64, String)> = people
        .into_iter()
        .map(|(name, n, at)| (name.clone(), label(&f, &name), n, when(at)))
        .collect();
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let main = page::blogs(&c.m, &cx, &rows);
    render(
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

fn activity_json(v: &Value) -> HttpResponse {
    HttpResponse::Ok()
        .content_type(ap::ACTIVITY_JSON)
        .insert_header((header::VARY, "Accept"))
        .insert_header(("access-control-allow-origin", "*"))
        .body(v.to_string())
}

/// The origin this request reached the box by, for addresses in what the
/// box hands out when it does not federate.
fn origin(req: &HttpRequest) -> String {
    let proto = match header(req, "x-losos-proto") {
        "https" => "https",
        _ => "http",
    };
    format!("{proto}://{}", header(req, "host"))
}

async fn blog(f: web::Data<Forum>, req: HttpRequest, path: web::Path<String>) -> HttpResponse {
    let name = path.into_inner();
    if !name_ok(&name) {
        return missing(f, req).await;
    }
    if ap::wants_activity(header(&req, "accept")) {
        let Some(origin) = f.federating() else {
            return HttpResponse::NotFound().finish();
        };
        let n = name.clone();
        let found = blocking(&f, move |f| {
            if !f.store.known(&n)? {
                return Err(Error::NotFound);
            }
            let (public, _) = f.store.keys(&n, ap::make_keys)?;
            Ok((f.store.display(&n)?, public))
        })
        .await;
        return match found {
            Ok((display, public)) => activity_json(
                &Actor {
                    origin: &origin,
                    name: &name,
                }
                .document(&display, &public),
            ),
            Err(_) => HttpResponse::NotFound().finish(),
        };
    }
    let c = ctx(&f, &req);
    let page_n = page_number(&req);
    let n = name.clone();
    let Ok((known, articles)) = blocking(&f, move |f| {
        Ok((f.store.known(&n)?, f.store.articles(&n, page_n)?))
    })
    .await
    else {
        return missing(f, req).await;
    };
    if !known && articles.is_empty() {
        return missing(f, req).await;
    }
    let handle = f
        .federating()
        .and(f.public_host())
        .map(|h| format!("@{name}@{h}"));
    let views: Vec<ArticleView> = articles.iter().map(|a| article_view(&f, a)).collect();
    let closed = closed_text(&c);
    let mut cx = c.context();
    cx.closed = closed.as_deref();
    let shown = label(&f, &name);
    let main = page::blog(
        &c.m,
        &cx,
        &name,
        &shown,
        &views,
        handle.as_deref(),
        page_n,
        articles.len() == store::PAGE,
    );
    render(&f, &req, &c, &shown, "blog", StatusCode::OK, main).await
}

/// An Atom feed of one blog, for readers that are not on the fediverse.
async fn feed(f: web::Data<Forum>, req: HttpRequest, path: web::Path<String>) -> HttpResponse {
    let name = path.into_inner();
    let n = name.clone();
    let Ok((display, articles)) = blocking(&f, move |f| {
        Ok((f.store.display(&n)?, f.store.articles(&n, 0)?))
    })
    .await
    else {
        return HttpResponse::NotFound().finish();
    };
    if articles.is_empty() {
        return HttpResponse::NotFound().finish();
    }
    let base = f.federating().unwrap_or_else(|| origin(&req));
    let esc = losos_page::html::escape;
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">",
    );
    let home = format!("{base}{}", page::blog_href(&name));
    xml.push_str(&format!(
        "<title>{}</title><id>{}</id><link href=\"{}\"/><link rel=\"self\" href=\"{}/feed.xml\"/><updated>{}</updated>",
        esc(&display),
        esc(&home),
        esc(&home),
        esc(&home),
        ap::rfc3339(articles.iter().map(|a| a.updated.unwrap_or(a.published)).max().unwrap_or(0))
    ));
    for a in &articles {
        let url = format!("{base}{}", page::article_href(&name, &a.slug));
        xml.push_str(&format!(
            "<entry><title>{}</title><id>{}</id><link href=\"{}\"/><published>{}</published><updated>{}</updated><author><name>{}</name></author><summary>{}</summary><content type=\"html\">{}</content></entry>",
            esc(&a.title),
            esc(&url),
            esc(&url),
            ap::rfc3339(a.published),
            ap::rfc3339(a.updated.unwrap_or(a.published)),
            esc(&display),
            esc(&a.summary),
            esc(&a.html)
        ));
    }
    xml.push_str("</feed>");
    HttpResponse::Ok()
        .content_type("application/atom+xml; charset=utf-8")
        .body(xml)
}

async fn outbox(f: web::Data<Forum>, path: web::Path<String>) -> HttpResponse {
    let Some(origin) = f.federating() else {
        return HttpResponse::NotFound().finish();
    };
    let name = path.into_inner();
    let n = name.clone();
    match blocking(&f, move |f| f.store.articles(&n, 0)).await {
        Ok(list) => activity_json(
            &Actor {
                origin: &origin,
                name: &name,
            }
            .outbox_document(&list),
        ),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

async fn followers(f: web::Data<Forum>, path: web::Path<String>) -> HttpResponse {
    let Some(origin) = f.federating() else {
        return HttpResponse::NotFound().finish();
    };
    let name = path.into_inner();
    let n = name.clone();
    match blocking(&f, move |f| f.store.followers(&n)).await {
        Ok(list) => activity_json(
            &Actor {
                origin: &origin,
                name: &name,
            }
            .followers_document(list.len()),
        ),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

async fn webfinger(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
    let (Some(origin), Some(host)) = (f.federating(), f.public_host()) else {
        return HttpResponse::NotFound().finish();
    };
    let resource = url::form_urlencoded::parse(req.query_string().as_bytes())
        .find(|(k, _)| k == "resource")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();
    let Some(name) = ap::webfinger_name(&resource, &host).map(str::to_string) else {
        return HttpResponse::NotFound().finish();
    };
    let n = name.clone();
    if !matches!(blocking(&f, move |f| f.store.known(&n)).await, Ok(true)) {
        return HttpResponse::NotFound().finish();
    }
    HttpResponse::Ok()
        .content_type("application/jrd+json")
        .insert_header(("access-control-allow-origin", "*"))
        .body(ap::webfinger(&origin, &host, &name).to_string())
}

/// `POST /blog/<name>/inbox`: what another server sends this blog. Only a
/// request signed by the actor it names is taken.
async fn inbox(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Bytes,
) -> HttpResponse {
    let Some(origin) = f.federating() else {
        return HttpResponse::ServiceUnavailable().finish();
    };
    let name = path.into_inner();
    if body.len() > ap::MAX_DOCUMENT {
        return HttpResponse::PayloadTooLarge().finish();
    }
    let Some(sig) = ap::parse_signature(header(&req, "signature")) else {
        return HttpResponse::Unauthorized().body("no signature");
    };
    let headers: Vec<(&str, String)> = req
        .headers()
        .iter()
        .filter_map(|(k, v)| Some((k.as_str(), v.to_str().ok()?.to_string())))
        .collect();
    let headers: Vec<(String, String)> = headers
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    let path_q = match req.query_string() {
        "" => req.path().to_string(),
        q => format!("{}?{q}", req.path()),
    };
    let result = blocking(&f, move |f| {
        if !f.store.known(&name)? {
            return Err(Error::NotFound);
        }
        let activity: Value =
            serde_json::from_slice(&body).map_err(|_| Error::Invalid("not JSON".into()))?;
        let (pem, actor) = ap::key_of(f.net.as_ref(), &sig.key_id)?;
        let hs: Vec<(&str, String)> = headers
            .iter()
            .map(|(k, v)| (k.as_str(), v.clone()))
            .collect();
        ap::verify(&sig, &pem, &path_q, &hs, &body, store::now())?;
        if activity["actor"].as_str() != actor["id"].as_str() {
            return Err(Error::Invalid("the activity is not from the signer".into()));
        }
        receive(f, &origin, &name, &activity, &actor)
    })
    .await;
    match result {
        Ok(()) => HttpResponse::Accepted().finish(),
        Err(Error::NotFound) => HttpResponse::NotFound().finish(),
        Err(e) => {
            tracing::info!(error = %e, "inbox refused an activity");
            HttpResponse::BadRequest().body(e.to_string())
        }
    }
}

/// One activity from another server, its signature checked.
fn receive(
    f: &Forum,
    origin: &str,
    name: &str,
    activity: &Value,
    actor: &Value,
) -> store::Result<()> {
    let me = Actor { origin, name };
    let actor_id = actor["id"].as_str().unwrap_or_default();
    match activity["type"].as_str() {
        Some("Follow") if activity["object"].as_str() == Some(me.id().as_str()) => {
            let inbox = ap::inbox_of(actor)
                .ok_or_else(|| Error::Invalid("the follower has no inbox".into()))?;
            f.store.follow(name, actor_id, &inbox)?;
            let accept = me.accept(activity);
            f.store.queue(name, &[inbox], &accept.to_string())
        }
        Some("Undo") if activity["object"]["type"].as_str() == Some("Follow") => {
            f.store.unfollow(name, actor_id)
        }
        Some("Create") => {
            let note = &activity["object"];
            let Some(reply_to) = note["inReplyTo"].as_str() else {
                return Ok(());
            };
            // A reply to one of this person's posts: the post's address is
            // `<actor>/<slug>`.
            let Some(slug) = reply_to.strip_prefix(&format!("{}/", me.id())) else {
                return Ok(());
            };
            let article = f.store.article(name, slug)?;
            let note_id = note["id"]
                .as_str()
                .ok_or_else(|| Error::Invalid("the note has no id".into()))?;
            if note["attributedTo"].as_str() != Some(actor_id) {
                return Err(Error::Invalid("the note is someone else's".into()));
            }
            let text = ap::text_of(note["content"].as_str().unwrap_or_default());
            let who = Person {
                name: ap::handle_of(actor),
                admin: false,
            };
            f.store
                .comment(
                    &who,
                    &comment_ref(name, slug),
                    &article.title,
                    &me.post(slug),
                    &text,
                    Some(note_id),
                )
                .map(|_| ())
        }
        Some("Delete") => {
            let id = activity["object"]["id"]
                .as_str()
                .or_else(|| activity["object"].as_str())
                .unwrap_or_default();
            f.store.delete_remote(id, actor_id)
        }
        _ => Ok(()),
    }
}

/// The Forum reference of a blog post's comments.
#[must_use]
pub fn comment_ref(name: &str, slug: &str) -> String {
    format!("blog:{name}/{slug}")
}

async fn article(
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

async fn write_page(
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

async fn edit_page(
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
fn announce(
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

async fn publish(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<String>,
    form: web::Form<ArticleForm>,
) -> HttpResponse {
    save_article(f, req, path.into_inner(), None, form.into_inner()).await
}

async fn republish(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<(String, String)>,
    form: web::Form<ArticleForm>,
) -> HttpResponse {
    let (name, slug) = path.into_inner();
    save_article(f, req, name, Some(slug), form.into_inner()).await
}

async fn save_article(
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

async fn unpublish(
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

async fn comment(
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

// ── JSON ──────────────────────────────────────────────────────────────────

fn api_error(e: &Error) -> HttpResponse {
    let status = match e {
        Error::Invalid(_) => StatusCode::BAD_REQUEST,
        Error::NotFound => StatusCode::NOT_FOUND,
        Error::Forbidden => StatusCode::FORBIDDEN,
        Error::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    no_store(HttpResponse::build(status)).json(json!({ "error": e.to_string() }))
}

fn api_ok(v: Value) -> HttpResponse {
    no_store(HttpResponse::Ok()).json(v)
}

/// `GET /api/forum/status`: whether people can write, and how the
/// fediverse finds the blogs.
async fn api_status(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
    let gate = f.gate();
    let who = f.person(&req);
    api_ok(json!({
        "open": gate.open,
        "reason": gate.reason,
        "federating": f.federating().is_some(),
        "host": f.public_host(),
        "me": who.as_ref().map(|p| &p.name),
    }))
}

async fn api_categories(f: web::Data<Forum>) -> HttpResponse {
    match blocking(&f, |f| f.store.categories()).await {
        Ok(c) => api_ok(json!({ "categories": c })),
        Err(e) => api_error(&e),
    }
}

async fn api_category(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<String>,
) -> HttpResponse {
    let slug = path.into_inner();
    let page_n = page_number(&req);
    match blocking(&f, move |f| {
        Ok((f.store.category(&slug)?, f.store.topics(&slug, page_n)?))
    })
    .await
    {
        Ok((c, t)) => api_ok(json!({ "category": c, "topics": t })),
        Err(e) => api_error(&e),
    }
}

async fn api_topic(f: web::Data<Forum>, req: HttpRequest, path: web::Path<i64>) -> HttpResponse {
    let id = path.into_inner();
    let page_n = page_number(&req);
    match blocking(&f, move |f| {
        Ok((f.store.topic(id)?, f.store.posts(id, page_n)?))
    })
    .await
    {
        Ok((t, p)) => api_ok(json!({ "topic": t, "posts": p })),
        Err(e) => api_error(&e),
    }
}

#[derive(Deserialize)]
struct ApiTopic {
    category: String,
    title: String,
    body: String,
}

/// A JSON write: the same person and gate rules as a form.
fn api_writer(f: &Forum, req: &HttpRequest) -> Result<Person, Box<HttpResponse>> {
    if cross_site(req) {
        return Err(Box::new(
            no_store(HttpResponse::Forbidden()).json(json!({ "error": "crossSite" })),
        ));
    }
    let Some(who) = f.person(req) else {
        return Err(Box::new(
            no_store(HttpResponse::Unauthorized()).json(json!({ "error": "signIn" })),
        ));
    };
    let gate = f.gate();
    if !gate.open {
        return Err(Box::new(no_store(HttpResponse::Conflict()).json(json!({
            "error": "the box's connection does not allow writing",
            "reason": gate.reason,
        }))));
    }
    Ok(who)
}

async fn api_start_topic(
    f: web::Data<Forum>,
    req: HttpRequest,
    body: web::Json<ApiTopic>,
) -> HttpResponse {
    let who = match api_writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let b = body.into_inner();
    match blocking(&f, move |f| {
        f.store.start_topic(&who, &b.category, &b.title, &b.body)
    })
    .await
    {
        Ok(t) => api_ok(json!({ "topic": t })),
        Err(e) => api_error(&e),
    }
}

async fn api_reply(
    f: web::Data<Forum>,
    req: HttpRequest,
    path: web::Path<i64>,
    body: web::Json<BodyForm>,
) -> HttpResponse {
    let who = match api_writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let id = path.into_inner();
    let text = body.into_inner().body;
    match blocking(&f, move |f| f.store.reply(&who, id, &text)).await {
        Ok(p) => api_ok(json!({ "post": p })),
        Err(e) => api_error(&e),
    }
}

/// `GET /api/forum/comments?ref=…`: the conversation under something,
/// `{topic: null, posts: []}` while nobody has said anything.
async fn api_comments(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
    let reference = url::form_urlencoded::parse(req.query_string().as_bytes())
        .find(|(k, _)| k == "ref")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();
    if reference.is_empty() {
        return api_error(&Error::Invalid("ref is needed".into()));
    }
    match blocking(&f, move |f| {
        let t = f.store.topic_by_ref(&reference)?;
        let posts = match &t {
            Some(t) => f.store.posts(t.id, 0)?,
            None => Vec::new(),
        };
        Ok((t, posts))
    })
    .await
    {
        Ok((t, p)) => api_ok(json!({ "topic": t, "posts": p })),
        Err(e) => api_error(&e),
    }
}

#[derive(Deserialize)]
struct ApiComment {
    #[serde(rename = "ref")]
    reference: String,
    title: String,
    #[serde(default)]
    url: String,
    body: String,
    /// Only the signed-in person may be the author over HTTP; a different
    /// name is refused rather than taken.
    author: Option<String>,
}

/// `POST /api/forum/comments {ref, title, url, body, author?}`: a comment
/// under something, which opens its topic in Blog comments the first time.
async fn api_comment(
    f: web::Data<Forum>,
    req: HttpRequest,
    body: web::Json<ApiComment>,
) -> HttpResponse {
    let who = match api_writer(&f, &req) {
        Ok(w) => w,
        Err(r) => return *r,
    };
    let b = body.into_inner();
    if b.author.as_deref().is_some_and(|a| a != who.name) {
        return api_error(&Error::Forbidden);
    }
    match blocking(&f, move |f| {
        f.store
            .comment(&who, &b.reference, &b.title, &b.url, &b.body, None)
    })
    .await
    {
        Ok((t, p)) => api_ok(json!({ "topic": t, "post": p })),
        Err(e) => api_error(&e),
    }
}

// ── Deliveries ────────────────────────────────────────────────────────────

/// One pass over the deliveries whose time has come: each is signed with
/// its author's key and posted, or tried again later.
pub fn deliver(f: &Forum) -> store::Result<usize> {
    let Some(origin) = f.federating() else {
        return Ok(0);
    };
    let due = f.store.due(20)?;
    let n = due.len();
    for d in due {
        let (_, private) = match f.store.keys(&d.author, ap::make_keys) {
            Ok(k) => k,
            Err(_) => {
                f.store.delivered(d.id)?;
                continue;
            }
        };
        let actor = Actor {
            origin: &origin,
            name: &d.author,
        };
        let sent = ap::sign_post(
            &private,
            &actor.key_id(),
            &d.inbox,
            d.body.as_bytes(),
            store::now(),
        )
        .and_then(|headers| f.net.post(&d.inbox, &headers, d.body.as_bytes()));
        match sent {
            Ok(()) => f.store.delivered(d.id)?,
            Err(e) => {
                tracing::info!(inbox = %d.inbox, error = %e, "delivery failed, trying again later");
                f.store.retry(d.id, d.attempts)?;
            }
        }
    }
    Ok(n)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
