use super::{header, web, Api, Articles, Blogs, Board, Comments, Forms, Forum, HttpRequest};
use super::{HttpResponse, Inbox, PersonActivity, Saving, Views, Writing};

// ── The routes ────────────────────────────────────────────────────────────

/// Every path the service answers.
pub struct Routes;

impl Routes {
    pub fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route(
            "/forum",
            web::get().to(|| async { Forms::see_other("/forum/") }),
        )
        .route("/forum/", web::get().to(Board::index))
        .route(
            "/forum/live.js",
            web::get().to(|| async { Routes::live_js() }),
        )
        .route("/forum/latest", web::get().to(Board::latest))
        .route("/forum/categories", web::post().to(Writing::add_category))
        .route("/forum/c/{slug}", web::get().to(Board::category))
        .route(
            "/forum/c/{slug}/topics",
            web::post().to(Writing::start_topic),
        )
        .route(
            "/forum/c/{slug}/messages",
            web::get().to(Board::channel_fragment),
        )
        .route("/forum/c/{slug}/messages", web::post().to(Writing::say))
        .route(
            "/forum/c/{slug}/posts/{post}/delete",
            web::post().to(Writing::delete_message),
        )
        .route("/forum/t/{id}", web::get().to(Board::topic))
        .route("/forum/t/{id}/replies", web::post().to(Writing::reply))
        .route("/forum/t/{id}/moderate", web::post().to(Writing::moderate))
        .route(
            "/forum/t/{id}/posts/{post}/edit",
            web::post().to(Writing::edit_post),
        )
        .route(
            "/forum/t/{id}/posts/{post}/delete",
            web::post().to(Writing::delete_post),
        )
        .route(
            "/blog",
            web::get().to(|| async { Forms::see_other("/blog/") }),
        )
        .route("/blog/", web::get().to(Blogs::blogs))
        .route("/blog/{name}", web::get().to(Blogs::blog))
        .route("/blog/{name}/feed.xml", web::get().to(Blogs::feed))
        .route("/blog/{name}/outbox", web::get().to(Inbox::outbox))
        .route("/blog/{name}/followers", web::get().to(Inbox::followers))
        .route("/blog/{name}/inbox", web::post().to(Inbox::inbox))
        .route("/blog/{name}/new", web::get().to(Articles::write_page))
        .route("/blog/{name}/new", web::post().to(Articles::publish))
        .route("/blog/{name}/{slug}", web::get().to(Articles::article))
        .route(
            "/blog/{name}/{slug}/edit",
            web::get().to(Articles::edit_page),
        )
        .route(
            "/blog/{name}/{slug}/edit",
            web::post().to(Articles::republish),
        )
        .route(
            "/blog/{name}/{slug}/delete",
            web::post().to(Saving::unpublish),
        )
        .route(
            "/blog/{name}/{slug}/comments",
            web::post().to(Saving::comment),
        )
        .route("/.well-known/webfinger", web::get().to(Inbox::webfinger))
        .route(
            "/api/forum/status",
            web::get().to(|f: web::Data<Forum>, req: HttpRequest| async move {
                Api::api_status(&f, &req)
            }),
        )
        .route("/api/forum/categories", web::get().to(Api::api_categories))
        .route("/api/forum/c/{slug}", web::get().to(Api::api_category))
        .route("/api/forum/t/{id}", web::get().to(Api::api_topic))
        .route("/api/forum/topics", web::post().to(Api::api_start_topic))
        .route("/api/forum/articles", web::post().to(Api::api_publish))
        .route("/api/forum/t/{id}/replies", web::post().to(Api::api_reply))
        .route(
            "/api/forum/people/{name}",
            web::get().to(PersonActivity::written),
        )
        .route("/api/forum/comments", web::get().to(Comments::api_comments))
        .route("/api/forum/comments", web::post().to(Comments::api_comment))
        .route("/health", web::get().to(|| async { "ok" }))
        .default_service(web::to(Views::missing));
    }

    pub(super) fn live_js() -> HttpResponse {
        HttpResponse::Ok()
            .content_type("text/javascript; charset=utf-8")
            .insert_header((header::CACHE_CONTROL, "public, max-age=3600"))
            .body(Script::Live.text())
    }
}

/// The live channel's script: asks for newer messages and adds them.
#[derive(Clone, Copy)]
enum Script {
    Live,
}

impl Script {
    fn text(self) -> &'static str {
        match self {
            Script::Live => include_str!("../live.js"),
        }
    }
}
